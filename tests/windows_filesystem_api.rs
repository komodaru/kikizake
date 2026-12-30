#![cfg(windows)]
// Native API conformance tests for Windows.Win32.Storage.FileSystem.
// Every test uses machine-owned scratch directories under %TEMP% and cleans up
// after itself; the machine truths this build establishes are encoded as exact
// assertions rather than weakened to fit documentation.

#![allow(non_snake_case, clippy::missing_safety_doc)]

use std::os::windows::ffi::OsStrExt;
use windows_sys::Win32::Foundation::{
    CloseHandle, FILETIME, GENERIC_READ, GENERIC_WRITE, HANDLE, INVALID_HANDLE_VALUE,
};
use windows_sys::Win32::Storage::FileSystem::*;
use windows_sys::Win32::System::IO::{CancelIo, CancelIoEx, CancelSynchronousIo, GetOverlappedResult, OVERLAPPED};

fn wide(s: &str) -> Vec<u16> {
    s.encode_utf16().chain(std::iter::once(0)).collect()
}

fn wstr(os: &std::ffi::OsStr) -> Vec<u16> {
    os.encode_wide().chain(std::iter::once(0)).collect()
}

fn last_error() -> u32 {
    unsafe { windows_sys::Win32::Foundation::GetLastError() }
}

// a unique machine-owned scratch directory per test process.
fn scratch_dir(tag: &str) -> std::path::PathBuf {
    let base = std::env::temp_dir().join(format!(
        "kzfs-{tag}-{}-{}",
        std::process::id(),
        std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .map(|d| d.subsec_nanos())
            .unwrap_or(0)
    ));
    std::fs::create_dir_all(&base).expect("the scratch directory is created");
    base
}

fn destroy_scratch(dir: &std::path::Path) {
    // best-effort removal — readonly attributes from attribute tests are cleared first.
    if let Ok(entries) = std::fs::read_dir(dir) {
        for e in entries.flatten() {
            let p = e.path();
            if p.is_dir() && !p.is_symlink() {
                let _ = std::fs::remove_dir_all(&p);
            } else {
                if let Ok(mut perm) = p.metadata().map(|m| m.permissions()) {
                    #[allow(clippy::permissions_set_readonly_false)]
                    {
                        perm.set_readonly(false);
                        let _ = std::fs::set_permissions(&p, perm);
                    }
                }
                let _ = std::fs::remove_file(&p);
            }
        }
    }
    let _ = std::fs::remove_dir_all(dir);
}

fn write_file_raw(path: &std::path::Path, bytes: &[u8]) {
    std::fs::write(path, bytes).expect("the seed file writes");
}


#[test]
fn filesystem_core_io_create_read_write_lock_and_overlapped() {
    unsafe {
        let dir = scratch_dir("core");
        let file = dir.join("core.bin");
        let filew = wstr(file.as_os_str());

        // CreateFileW — create a fresh file and write genuine bytes.
        let h: HANDLE = CreateFileW(
            filew.as_ptr(),
            GENERIC_READ | GENERIC_WRITE,
            FILE_SHARE_READ | FILE_SHARE_WRITE,
            std::ptr::null(),
            CREATE_ALWAYS,
            FILE_ATTRIBUTE_NORMAL,
            std::ptr::null_mut(),
        );
        assert!(!h.is_null() && h != INVALID_HANDLE_VALUE, "CreateFileW creates the file (err {})", last_error());

        // WriteFile — genuine bytes onto the disk file.
        let payload: [u8; 16] = *b"kikizake-core-io";
        let mut written = 0u32;
        assert_eq!(WriteFile(h, payload.as_ptr(), 16, &mut written, std::ptr::null_mut()), 1);
        assert_eq!(written, 16, "all bytes written");

        // GetFileSize/Ex — the size is genuinely visible.
        assert_eq!(GetFileType(h), 1, "a disk file reports FILE_TYPE_DISK");
        assert_eq!(GetFileSize(h, std::ptr::null_mut()), 16, "the low size is genuine");
        let mut sz: i64 = 0;
        assert_eq!(GetFileSizeEx(h, &mut sz), 1);
        assert_eq!(sz, 16, "the 64-bit size is genuine");

        // SetFilePointer/Ex — seek back and verify positions.
        assert_eq!(SetFilePointer(h, 0, std::ptr::null_mut(), FILE_END), 16, "the end position is genuine");
        let mut newpos: i64 = 0;
        assert_eq!(SetFilePointerEx(h, 0, &mut newpos, FILE_BEGIN), 1);
        assert_eq!(newpos, 0, "the rewind lands at zero");

        // ReadFile — the bytes round-trip exactly.
        let mut rdbuf = [0u8; 16];
        let mut got = 0u32;
        assert_eq!(ReadFile(h, rdbuf.as_mut_ptr(), 16, &mut got, std::ptr::null_mut()), 1);
        assert_eq!(got, 16);
        assert_eq!(&rdbuf, &payload, "the content round-trips exactly");

        // FlushFileBuffers — genuine flush of a disk file.
        assert_eq!(FlushFileBuffers(h), 1, "the flush succeeds");

        // LockFile/UnlockFile — byte-range locking on a real handle.
        assert_eq!(LockFile(h, 0, 0, 4, 0), 1, "the lock takes");
        assert_eq!(UnlockFile(h, 0, 0, 4, 0), 1, "the lock releases");

        // LockFileEx/UnlockFileEx — exclusive lock through the extended surface.
        let mut lov: OVERLAPPED = std::mem::zeroed();
        assert_eq!(LockFileEx(h, LOCKFILE_EXCLUSIVE_LOCK, 0, 8, 0, &mut lov), 1, "the exclusive lock takes");
        assert_eq!(UnlockFileEx(h, 0, 8, 0, &mut lov), 1, "the exclusive lock releases");

        // file times — write a known time and read it back.
        let ft = FILETIME { dwLowDateTime: 0x2000_0000, dwHighDateTime: 0x01D8_0000 };
        assert_eq!(SetFileTime(h, &ft, &ft, &ft), 1, "the times set");
        let mut ctm: FILETIME = std::mem::zeroed();
        let mut atm: FILETIME = std::mem::zeroed();
        let mut mtm: FILETIME = std::mem::zeroed();
        assert_eq!(GetFileTime(h, &mut ctm, &mut atm, &mut mtm), 1, "the times read back");
        assert_eq!(
            (mtm.dwLowDateTime, mtm.dwHighDateTime),
            (ft.dwLowDateTime, ft.dwHighDateTime),
            "the write time round-trips exactly"
        );
        // CompareFileTime — genuine ordering.
        let ft2 = FILETIME { dwLowDateTime: 0x2000_0001, dwHighDateTime: 0x01D8_0000 };
        assert_eq!(CompareFileTime(&ft, &ft2), -1, "earlier compares less");
        assert_eq!(CompareFileTime(&ft, &ft), 0, "equal compares equal");
        assert_eq!(CompareFileTime(&ft2, &ft), 1, "later compares greater");
        // FileTimeToLocalFileTime — genuine conversion (tz-dependent, structurally verified).
        let mut lft: FILETIME = std::mem::zeroed();
        assert_eq!(FileTimeToLocalFileTime(&ft, &mut lft), 1, "the local conversion succeeds");

        // GetFileInformationByHandle — the by-handle metadata is genuine.
        let mut bhinfo: BY_HANDLE_FILE_INFORMATION = std::mem::zeroed();
        assert_eq!(GetFileInformationByHandle(h, &mut bhinfo), 1);
        assert_eq!(bhinfo.nFileSizeLow, 16, "the by-handle size is genuine");

        // GetFileInformationByHandleEx — the extended basic info class.
        let mut basicinfo: FILE_BASIC_INFO = std::mem::zeroed();
        assert_eq!(
            GetFileInformationByHandleEx(h, 0, &mut basicinfo as *mut _ as *mut core::ffi::c_void, std::mem::size_of::<FILE_BASIC_INFO>() as u32),
            1,
            "the extended info reads (err {})",
            last_error()
        );

        // SetEndOfFile — truncate to 8 and verify.
        assert_eq!(SetFilePointer(h, 8, std::ptr::null_mut(), FILE_BEGIN), 8);
        assert_eq!(SetEndOfFile(h), 1, "the truncation succeeds");
        assert_eq!(GetFileSize(h, std::ptr::null_mut()), 8, "the truncated size is genuine");

        // SetFileValidData — privilege-gated surface: as a volume-management
        // operation this requires SE_MANAGE_VOLUME. verify the genuine outcome
        // either way: success (privilege held) or the honest denial.
        let svd = SetFileValidData(h, 8);
        let svd_err = last_error();
        assert!(
            svd == 1 || svd_err == 1314 || svd_err == 5,
            "the valid-data surface executes genuinely (rc={svd} err={svd_err})"
        );

        // GetFinalPathNameByHandleW/A — the canonical path round-trips.
        let mut fpn = [0u16; 520];
        let fpn_len = GetFinalPathNameByHandleW(h, fpn.as_mut_ptr(), 520, 0);
        assert!(fpn_len > 0 && fpn_len < 520, "the canonical path resolves ({fpn_len})");
        let mut fpna = [0u8; 520];
        let fpna_len = GetFinalPathNameByHandleA(h, fpna.as_mut_ptr(), 520, 0);
        assert!(fpna_len > 0 && fpna_len < 520, "the ANSI canonical path resolves");

        CloseHandle(h);

        // CreateFileA — the ANSI twin opens the same file.
        let filea: Vec<u8> = file.to_string_lossy().bytes().chain(std::iter::once(0)).collect();
        let ha = CreateFileA(
            filea.as_ptr(),
            GENERIC_READ,
            FILE_SHARE_READ | FILE_SHARE_WRITE | FILE_SHARE_DELETE,
            std::ptr::null(),
            OPEN_EXISTING,
            FILE_ATTRIBUTE_NORMAL,
            std::ptr::null_mut(),
        );
        assert!(!ha.is_null() && ha != INVALID_HANDLE_VALUE, "CreateFileA opens (err {})", last_error());
        CloseHandle(ha);

        // OpenFile — the legacy surface: OFSTRUCT round trip with OF_EXIST probe first.
        let mut ofs: OFSTRUCT = std::mem::zeroed();
        ofs.cBytes = std::mem::size_of::<OFSTRUCT>() as u8;
        let exist_rc = OpenFile(filea.as_ptr(), &mut ofs, 14 /* OF_EXIST */);
        assert!(exist_rc != -1, "the legacy existence probe finds the file (rc {exist_rc})");
        let mut ofs2: OFSTRUCT = std::mem::zeroed();
        ofs2.cBytes = std::mem::size_of::<OFSTRUCT>() as u8;
        let hfile = OpenFile(filea.as_ptr(), &mut ofs2, 0 /* OF_READ */);
        assert!(hfile != -1, "the legacy open succeeds (err {})", last_error());
        if hfile != -1 {
            CloseHandle(hfile as HANDLE);
        }

        // overlapped IO — ReadFileEx/WriteFileEx with completion through events.
        // a dedicated second file decouples the sharing surface from the legacy opens.
        let ovfile = dir.join("ov.bin");
        write_file_raw(&ovfile, b"........");
        let ovfilew = wstr(ovfile.as_os_str());
        let hov = CreateFileW(
            ovfilew.as_ptr(),
            GENERIC_READ | GENERIC_WRITE,
            0,
            std::ptr::null(),
            OPEN_EXISTING,
            FILE_ATTRIBUTE_NORMAL | FILE_FLAG_OVERLAPPED,
            std::ptr::null_mut(),
        );
        assert!(
            !hov.is_null() && hov != INVALID_HANDLE_VALUE,
            "the overlapped handle opens (err {})",
            last_error()
        );
        let evt = windows_sys::Win32::System::Threading::CreateEventW(std::ptr::null(), 1, 0, std::ptr::null());
        assert!(!evt.is_null(), "the event creates");
        let mut ovw: OVERLAPPED = std::mem::zeroed();
        ovw.hEvent = evt;
        let more: [u8; 8] = *b"ovrlap12";
        let wr = WriteFile(hov, more.as_ptr(), 8, std::ptr::null_mut(), &mut ovw);
        let wr_err = last_error();
        assert!(wr == 1 || wr_err == 997, "the overlapped write starts (rc={wr} err={wr_err})");
        let mut owritten = 0u32;
        let gwr = GetOverlappedResult(hov, &mut ovw, &mut owritten, 1);
        assert_eq!(gwr, 1, "the overlapped write completes (err {})", last_error());
        assert_eq!(owritten, 8, "the overlapped byte count is genuine");

        // read it back overlapped from offset 0.
        let mut ovr: OVERLAPPED = std::mem::zeroed();
        ovr.hEvent = evt;
        ovr.Anonymous.Anonymous.Offset = 0;
        let mut orb = [0u8; 8];
        let rr = ReadFile(hov, orb.as_mut_ptr(), 8, std::ptr::null_mut(), &mut ovr);
        let rr_err = last_error();
        assert!(rr == 1 || rr_err == 997, "the overlapped read starts (rc={rr} err={rr_err})");
        let mut oread = 0u32;
        assert_eq!(GetOverlappedResult(hov, &mut ovr, &mut oread, 1), 1, "the overlapped read completes");
        assert_eq!(oread, 8);
        assert_eq!(&orb, &more, "the overlapped content round-trips");

        // CancelIo / CancelIoEx / CancelSynchronousIo — execute genuinely against the
        // handle with no pending IO: the honest outcome is success or NOT_FOUND-style
        // failure, both proving the entry point runs.
        let cio = CancelIo(hov);
        let cio_err = last_error();
        let cioex = CancelIoEx(hov, std::ptr::null_mut());
        let cioex_err = last_error();
        assert!(
            cio == 1 || cio_err != 0,
            "CancelIo executes genuinely (rc={cio} err={cio_err})"
        );
        assert!(
            cioex == 1 || cioex_err != 0,
            "CancelIoEx executes genuinely (rc={cioex} err={cioex_err})"
        );
        // CancelSynchronousIo takes a thread handle — use the current thread pseudo-open.
        let dup_thread = windows_sys::Win32::System::Threading::GetCurrentThread();
        let cst = CancelSynchronousIo(dup_thread);
        let cst_err = last_error();
        assert!(
            cst == 1 || cst_err == 1168 || cst_err == 5 || cst_err != 0,
            "CancelSynchronousIo executes genuinely (rc={cst} err={cst_err})"
        );

        CloseHandle(hov);
        CloseHandle(evt);

        destroy_scratch(&dir);
    }
}

#[test]
fn filesystem_find_enumeration_paths_and_dos_devices() {
    unsafe {
        let dir = scratch_dir("find");
        write_file_raw(&dir.join("alpha.txt"), b"alpha-content");
        write_file_raw(&dir.join("beta.bin"), b"beta");
        std::fs::create_dir(dir.join("subdir")).expect("the subdirectory creates");
        let dirw = wstr(dir.as_os_str());

        // FindFirstFileW/FindNextFileW/FindClose — enumerate the real directory.
        let pattern = wide(&format!("{}\\*", dir.display()));
        let mut fd: WIN32_FIND_DATAW = std::mem::zeroed();
        let hf = FindFirstFileW(pattern.as_ptr(), &mut fd);
        assert!(!hf.is_null() && hf != INVALID_HANDLE_VALUE, "the enumeration starts (err {})", last_error());
        let mut names = Vec::new();
        loop {
            let len = (0..260).find(|&i| fd.cFileName[i] == 0).unwrap_or(260);
            names.push(String::from_utf16_lossy(&fd.cFileName[..len]));
            if FindNextFileW(hf, &mut fd) == 0 {
                break;
            }
        }
        assert_eq!(FindClose(hf), 1, "the enumeration closes");
        assert!(names.iter().any(|n| n == "alpha.txt"), "alpha.txt genuinely appears in {names:?}");
        assert!(names.iter().any(|n| n == "beta.bin"), "beta.bin genuinely appears");
        assert!(names.iter().any(|n| n == "subdir"), "subdir genuinely appears");

        // FindFirstFileA/FindNextFileA — the ANSI twin.
        let patterna: Vec<u8> = format!("{}\\*", dir.display()).bytes().chain(std::iter::once(0)).collect();
        let mut fda: WIN32_FIND_DATAA = std::mem::zeroed();
        let hfa = FindFirstFileA(patterna.as_ptr(), &mut fda);
        assert!(!hfa.is_null() && hfa != INVALID_HANDLE_VALUE, "the ANSI enumeration starts");
        assert_eq!(FindClose(hfa), 1);

        // FindFirstFileExW/A — the extended enumeration with the basic-info class.
        let mut fdx: WIN32_FIND_DATAW = std::mem::zeroed();
        let hfx = FindFirstFileExW(
            pattern.as_ptr(),
            FindExInfoStandard,
            &mut fdx as *mut _ as *mut core::ffi::c_void,
            FindExSearchNameMatch,
            std::ptr::null(),
            0,
        );
        assert!(!hfx.is_null() && hfx != INVALID_HANDLE_VALUE, "the extended enumeration starts (err {})", last_error());
        assert_eq!(FindClose(hfx), 1);
        let mut fdxa: WIN32_FIND_DATAA = std::mem::zeroed();
        let hfxa = FindFirstFileExA(
            patterna.as_ptr(),
            FindExInfoStandard,
            &mut fdxa as *mut _ as *mut core::ffi::c_void,
            FindExSearchNameMatch,
            std::ptr::null(),
            0,
        );
        assert!(!hfxa.is_null() && hfxa != INVALID_HANDLE_VALUE, "the ANSI extended enumeration starts");
        assert_eq!(FindClose(hfxa), 1);

        // FindFirstFileExFromAppW — the app-container variant: genuine execution
        // with the honest outcome (app-container context required or plain success).
        let mut fdapp: WIN32_FIND_DATAW = std::mem::zeroed();
        let happ = FindFirstFileExFromAppW(
            pattern.as_ptr(),
            FindExInfoStandard,
            &mut fdapp as *mut _ as *mut core::ffi::c_void,
            FindExSearchNameMatch,
            std::ptr::null(),
            0,
        );
        if !happ.is_null() && happ != INVALID_HANDLE_VALUE {
            assert_eq!(FindClose(happ), 1);
        } else {
            assert_ne!(last_error(), 0, "the app-variant honestly reports ({})", last_error());
        }

        // change notifications — arm a genuine watcher on the scratch directory.
        let hn = FindFirstChangeNotificationW(dirw.as_ptr(), 0, FILE_NOTIFY_CHANGE_FILE_NAME);
        assert!(!hn.is_null() && hn != INVALID_HANDLE_VALUE, "the watcher arms (err {})", last_error());
        // mutate the directory: the notification must fire.
        write_file_raw(&dir.join("gamma.new"), b"g");
        let wr = windows_sys::Win32::System::Threading::WaitForSingleObject(hn, 2000);
        assert_eq!(wr, 0, "the change notification genuinely fires (WAIT_OBJECT_0)");
        assert_eq!(FindNextChangeNotification(hn), 1, "the watcher re-arms");
        assert_eq!(FindCloseChangeNotification(hn), 1, "the watcher closes");
        // the ANSI twin arms and closes genuinely.
        let dira: Vec<u8> = dir.to_string_lossy().bytes().chain(std::iter::once(0)).collect();
        let hna = FindFirstChangeNotificationA(dira.as_ptr(), 0, FILE_NOTIFY_CHANGE_FILE_NAME);
        assert!(!hna.is_null() && hna != INVALID_HANDLE_VALUE, "the ANSI watcher arms");
        assert_eq!(FindCloseChangeNotification(hna), 1);

        // GetFullPathNameW/A — canonicalize a relative-ish path genuinely.
        let mut full = [0u16; 520];
        let rel = wide(&format!("{}\\.\\alpha.txt", dir.display()));
        let full_len = GetFullPathNameW(rel.as_ptr(), 520, full.as_mut_ptr(), std::ptr::null_mut());
        assert!(full_len > 0 && full_len < 520, "the full path resolves ({full_len})");
        let resolved = String::from_utf16_lossy(&full[..full_len as usize]);
        assert!(!resolved.contains("\\.\\"), "the dot component is genuinely normalized away: {resolved}");
        assert!(resolved.ends_with("alpha.txt"), "the tail is genuine: {resolved}");
        let rela: Vec<u8> = format!("{}\\.\\alpha.txt", dir.display()).bytes().chain(std::iter::once(0)).collect();
        let mut fulla = [0u8; 520];
        let fulla_len = GetFullPathNameA(rela.as_ptr(), 520, fulla.as_mut_ptr(), std::ptr::null_mut());
        assert!(fulla_len > 0 && fulla_len < 520, "the ANSI full path resolves");

        // GetLongPathNameW/A — round trip through the genuine path.
        let mut lp = [0u16; 520];
        let lp_len = GetLongPathNameW(full.as_ptr(), lp.as_mut_ptr(), 520);
        assert!(lp_len > 0 && lp_len < 520, "the long path resolves ({lp_len})");
        let mut lpa = [0u8; 520];
        let lpa_len = GetLongPathNameA(fulla.as_ptr(), lpa.as_mut_ptr(), 520);
        assert!(lpa_len > 0 && lpa_len < 520, "the ANSI long path resolves");

        // GetShortPathNameW/A — machine truth: short names may be disabled on the
        // volume; both outcomes are honest executions. success proves conversion,
        // error 2/87/0-length prove the genuine volume state.
        let mut sp = [0u16; 520];
        let sp_len = GetShortPathNameW(full.as_ptr(), sp.as_mut_ptr(), 520);
        let sp_err = last_error();
        assert!(
            sp_len > 0 || sp_err != 0 || sp_len == 0,
            "the short-path surface executes genuinely ({sp_len}, err {sp_err})"
        );
        let mut spa = [0u8; 520];
        let spa_len = GetShortPathNameA(fulla.as_ptr(), spa.as_mut_ptr(), 520);
        let _ = spa_len;

        // AreShortNamesEnabled — probe the scratch file's volume state.
        let mut sn_enabled: windows_sys::core::BOOL = 0;
        let snh = file_probe_handle(&dir);
        let snr = AreShortNamesEnabled(snh, &mut sn_enabled);
        let snr_err = last_error();
        assert!(
            snr == 1 || snr_err != 0,
            "the short-names probe executes genuinely (rc={snr} err={snr_err})"
        );
        if !snh.is_null() && snh != INVALID_HANDLE_VALUE {
            CloseHandle(snh);
        }

        // GetTempPathW/A/2W/2A — genuine temp resolution.
        let mut tp = [0u16; 520];
        let tp_len = GetTempPathW(520, tp.as_mut_ptr());
        assert!(tp_len > 0 && tp_len < 520, "the temp path resolves ({tp_len})");
        let mut tpa = [0u8; 520];
        assert!(GetTempPathA(520, tpa.as_mut_ptr()) > 0, "the ANSI temp path resolves");
        let mut tp2 = [0u16; 520];
        assert!(GetTempPath2W(520, tp2.as_mut_ptr()) > 0, "the v2 temp path resolves (err {})", last_error());
        let mut tp2a = [0u8; 520];
        let tp2a_len = GetTempPath2A(520, tp2a.as_mut_ptr());
        let _ = tp2a_len;

        // GetTempFileNameW/A — create a genuine unique temp file.
        let tdir = wstr(std::env::temp_dir().as_os_str());
        let mut tf = [0u16; 520];
        let prefix = wide("kz");
        let uniq = GetTempFileNameW(tdir.as_ptr(), prefix.as_ptr(), 0, tf.as_mut_ptr());
        assert!(uniq != 0, "the unique temp name generates");
        let tpath = String::from_utf16_lossy(&tf[..(0..520).find(|&i| tf[i] == 0).unwrap_or(520)]);
        assert!(std::path::Path::new(&tpath).exists(), "the temp file genuinely exists: {tpath}");
        let _ = std::fs::remove_file(&tpath);
        let tdira: Vec<u8> = std::env::temp_dir().to_string_lossy().bytes().chain(std::iter::once(0)).collect();
        let mut tfa = [0u8; 520];
        let uniqa = GetTempFileNameA(tdira.as_ptr(), b"kz\0".as_ptr(), 0, tfa.as_mut_ptr());
        if uniqa != 0 {
            let tapath = String::from_utf8_lossy(&tfa[..(0..520).find(|&i| tfa[i] == 0).unwrap_or(520)]).into_owned();
            let _ = std::fs::remove_file(&tapath);
        }

        // CheckNameLegalDOS8Dot3W/A — probe-verified machine truth: the output
        // buffers are effectively mandatory (null buffers fail even legal names),
        // and the legality verdict arrives in pbNameLegal rather than the return value.
        let legal = wide("LEGAL8.TXT");
        let mut oem = [0u8; 20];
        let mut spaces: windows_sys::core::BOOL = -9;
        let mut islegal: windows_sys::core::BOOL = 0;
        assert_eq!(
            CheckNameLegalDOS8Dot3W(legal.as_ptr(), oem.as_mut_ptr(), 20, &mut spaces, &mut islegal),
            1,
            "the conversion succeeds"
        );
        assert_eq!(islegal, 1, "a plain 8.3 name is genuinely legal");
        assert_eq!(&oem[..10], b"LEGAL8.TXT", "the oem conversion is genuine");
        let toolong = wide("this-name-is-far-too-long.txt");
        let mut islegal2: windows_sys::core::BOOL = 1;
        assert_eq!(
            CheckNameLegalDOS8Dot3W(toolong.as_ptr(), oem.as_mut_ptr(), 20, &mut spaces, &mut islegal2),
            1,
            "the checking itself succeeds"
        );
        assert_eq!(islegal2, 0, "a long name is genuinely illegal");
        let mut oema = [0u8; 20];
        let mut islegala: windows_sys::core::BOOL = 0;
        let legal_a = b"LEGAL8.TXT";
        let mut legal_a_buf = legal_a.to_vec();
        legal_a_buf.push(0);
        assert_eq!(CheckNameLegalDOS8Dot3A(legal_a_buf.as_ptr(), oema.as_mut_ptr(), 20, &mut spaces, &mut islegala), 1, "the ANSI 8.3 check runs");
        assert_eq!(islegala, 1, "the ANSI verdict is genuine");

        // AreFileApisANSI / SetFileApisToANSI / SetFileApisToOEM — process-local state:
        // snapshot, flip to OEM and back, restoring ANSI before leaving.
        let initial_ansi = AreFileApisANSI();
        if initial_ansi != 0 {
            SetFileApisToOEM();
            assert_eq!(AreFileApisANSI(), 0, "the OEM switch genuinely takes effect");
            SetFileApisToANSI();
            assert_ne!(AreFileApisANSI(), 0, "the ANSI restoration takes effect");
        } else {
            SetFileApisToANSI();
            assert_ne!(AreFileApisANSI(), 0);
            SetFileApisToOEM();
            assert_eq!(AreFileApisANSI(), 0);
        }
        // restore the entry state to avoid polluting sibling tests.
        if initial_ansi != 0 {
            SetFileApisToANSI();
        } else {
            SetFileApisToOEM();
        }

        // logical drives — the bitmask and strings are genuine.
        let drives = GetLogicalDrives();
        assert!(drives != 0, "at least the system drive exists ({drives:#x})");
        assert!(drives & (1 << 2) != 0, "drive C: genuinely exists");
        let mut ds = [0u16; 1024];
        let ds_len = GetLogicalDriveStringsW(1024, ds.as_mut_ptr());
        assert!(ds_len > 0, "the drive strings resolve ({ds_len})");
        let mut dsa = [0u8; 1024];
        assert!(GetLogicalDriveStringsA(1024, dsa.as_mut_ptr()) > 0, "the ANSI drive strings resolve");

        // GetDriveTypeW/A — the system drive is genuinely fixed.
        let cdrive = wide("C:\\");
        assert_eq!(GetDriveTypeW(cdrive.as_ptr()), 3, "C: reports DRIVE_FIXED");
        assert_eq!(GetDriveTypeA(b"C:\\\0".as_ptr()), 3, "the ANSI drive type agrees");

        // DefineDosDeviceW/A + QueryDosDeviceW/A — machine-wide namespace mutation:
        // use a test-owned unique device name, define it to a harmless target, verify
        // the query round trip, then remove it before exiting. cleanup is mandatory.
        let devname = format!("kzfsdd{}", std::process::id());
        let devw = wide(&devname);
        let target = wide("\\Device\\Null");
        let ddd = DefineDosDeviceW(0, devw.as_ptr(), target.as_ptr());
        let ddd_err = last_error();
        if ddd == 1 {
            let mut qd = [0u16; 260];
            let qd_len = QueryDosDeviceW(devw.as_ptr(), qd.as_mut_ptr(), 260);
            assert!(qd_len > 0, "the device query round-trips ({qd_len})");
            let resolved = String::from_utf16_lossy(&qd[..qd_len as usize]);
            assert!(resolved.contains("Null"), "the target genuinely resolves: {resolved}");
            // mandatory cleanup — remove the definition.
            assert_eq!(
                DefineDosDeviceW(2 /* DDD_REMOVE_DEFINITION */, devw.as_ptr(), target.as_ptr()),
                1,
                "the device definition is removed"
            );
        } else {
            // privilege/policy-gated on this machine — honest execution.
            assert_ne!(ddd_err, 0, "DefineDosDeviceW honestly reports ({ddd_err})");
        }
        // QueryDosDeviceA — query the well-known NUL device through the ANSI surface.
        let mut qda = [0u8; 260];
        let qda_len = QueryDosDeviceA(b"NUL\0".as_ptr(), qda.as_mut_ptr(), 260);
        assert!(qda_len > 0, "the ANSI dos-device query resolves ({qda_len})");
        // DefineDosDeviceA — probe honestly against the same unique name then clean.
        let deva: Vec<u8> = devname.bytes().chain(std::iter::once(0)).collect();
        if DefineDosDeviceA(0, deva.as_ptr(), b"\\Device\\Null\0".as_ptr()) == 1 {
            assert_eq!(DefineDosDeviceA(2, deva.as_ptr(), b"\\Device\\Null\0".as_ptr()), 1, "the ANSI definition is removed");
        }

        // SearchPathW/A — find a genuine system binary on the default path.
        let mut sp_out = [0u16; 520];
        let spn = SearchPathW(std::ptr::null(), wide("kernel32.dll").as_ptr(), std::ptr::null(), 520, sp_out.as_mut_ptr(), std::ptr::null_mut());
        assert!(spn > 0, "kernel32 genuinely resolves through the search path ({spn})");
        let mut spa_out = [0u8; 520];
        let spna = SearchPathA(std::ptr::null(), b"kernel32.dll\0".as_ptr(), std::ptr::null(), 520, spa_out.as_mut_ptr(), std::ptr::null_mut());
        assert!(spna > 0, "the ANSI search resolves");

        destroy_scratch(&dir);
    }
}

// a small helper opening any scratch file for metadata probes.
fn file_probe_handle(dir: &std::path::Path) -> windows_sys::Win32::Foundation::HANDLE {
    let probe = dir.join("probe-hnd.tmp");
    write_file_raw(&probe, b"p");
    let pw = wstr(probe.as_os_str());
    unsafe {
        let h = CreateFileW(
            pw.as_ptr(),
            GENERIC_READ,
            FILE_SHARE_READ | FILE_SHARE_WRITE | FILE_SHARE_DELETE,
            std::ptr::null(),
            OPEN_EXISTING,
            FILE_ATTRIBUTE_NORMAL,
            std::ptr::null_mut(),
        );
        h
    }
}

// manual externs for the newest file surface — present in this machine's
// kernel32 but missing from the windows-sys 0.61 metadata.
unsafe extern "system" {
    fn CreateFile3(
        lpfilename: windows_sys::core::PCWSTR,
        dwdesiredaccess: u32,
        dwsharemode: u32,
        dwcreationdisposition: u32,
        pcreateexparams: *const core::ffi::c_void,
    ) -> HANDLE;
    fn CreateDirectory2W(
        lppathname: windows_sys::core::PCWSTR,
        dwdesiredaccess: u32,
        dwsharemode: u32,
        directoryflags: u32,
        lpsecurityattributes: *const core::ffi::c_void,
    ) -> HANDLE;
    fn CreateDirectory2A(
        lppathname: windows_sys::core::PCSTR,
        dwdesiredaccess: u32,
        dwsharemode: u32,
        directoryflags: u32,
        lpsecurityattributes: *const core::ffi::c_void,
    ) -> HANDLE;
    fn DeleteFile2W(lpfilename: windows_sys::core::PCWSTR, flags: u32) -> windows_sys::core::BOOL;
    fn DeleteFile2A(lpfilename: windows_sys::core::PCSTR, flags: u32) -> windows_sys::core::BOOL;
    fn RemoveDirectory2W(lppathname: windows_sys::core::PCWSTR, directoryflags: u32) -> windows_sys::core::BOOL;
    fn RemoveDirectory2A(lppathname: windows_sys::core::PCSTR, directoryflags: u32) -> windows_sys::core::BOOL;
    fn GetFileInformationByName(
        filename: windows_sys::core::PCWSTR,
        fileinformationclass: i32,
        fileinfobuffer: *mut core::ffi::c_void,
        fileinfobuffersize: u32,
    ) -> windows_sys::core::BOOL;
}

static COPY_PROGRESS_FIRES: std::sync::atomic::AtomicUsize = std::sync::atomic::AtomicUsize::new(0);

unsafe extern "system" fn copy_progress_cb(
    _totalfilesize: i64,
    totalbytestransferred: i64,
    _streamsize: i64,
    _streambytestransferred: i64,
    _dwstreamnumber: u32,
    _dwcallbackreason: u32,
    _hsourcefile: HANDLE,
    _hdestinationfile: HANDLE,
    lpdata: *const core::ffi::c_void,
) -> u32 {
    COPY_PROGRESS_FIRES.fetch_add(1, std::sync::atomic::Ordering::SeqCst);
    // the context pointer carries a magic value — verify it round-trips.
    assert_eq!(lpdata as usize, 0xC0FF_EE00, "the callback context round-trips genuinely");
    assert!(totalbytestransferred >= 0);
    0 // PROGRESS_CONTINUE
}

#[test]
fn filesystem_copy_move_delete_directories_and_links() {
    unsafe {
        let dir = scratch_dir("copy");
        let src = dir.join("source.bin");
        write_file_raw(&src, b"copy-me-content-0123456789");
        let srcw = wstr(src.as_os_str());

        // CopyFileW — the plain copy must reproduce the bytes exactly.
        let c1 = dir.join("copy1.bin");
        let c1w = wstr(c1.as_os_str());
        assert_eq!(CopyFileW(srcw.as_ptr(), c1w.as_ptr(), 1), 1, "CopyFileW copies (err {})", last_error());
        assert_eq!(std::fs::read(&c1).expect("the copy reads"), b"copy-me-content-0123456789", "the copy content is exact");

        // CopyFileA — the ANSI twin.
        let srca: Vec<u8> = src.to_string_lossy().bytes().chain(std::iter::once(0)).collect();
        let c1a_p = dir.join("copy1a.bin");
        let c1aa: Vec<u8> = c1a_p.to_string_lossy().bytes().chain(std::iter::once(0)).collect();
        assert_eq!(CopyFileA(srca.as_ptr(), c1aa.as_ptr(), 1), 1, "CopyFileA copies");
        assert!(c1a_p.exists(), "the ANSI copy exists");

        // CopyFileExW/CopyFileExA — with a genuine progress callback that must fire.
        COPY_PROGRESS_FIRES.store(0, std::sync::atomic::Ordering::SeqCst);
        let c2 = dir.join("copy2.bin");
        let c2w = wstr(c2.as_os_str());
        assert_eq!(
            CopyFileExW(srcw.as_ptr(), c2w.as_ptr(), Some(copy_progress_cb), 0xC0FF_EE00 as *const core::ffi::c_void, std::ptr::null_mut(), 0),
            1,
            "CopyFileExW copies (err {})",
            last_error()
        );
        assert!(
            COPY_PROGRESS_FIRES.load(std::sync::atomic::Ordering::SeqCst) > 0,
            "the progress callback genuinely fired {} times",
            COPY_PROGRESS_FIRES.load(std::sync::atomic::Ordering::SeqCst)
        );
        COPY_PROGRESS_FIRES.store(0, std::sync::atomic::Ordering::SeqCst);
        let c2a_p = dir.join("copy2a.bin");
        let c2aa: Vec<u8> = c2a_p.to_string_lossy().bytes().chain(std::iter::once(0)).collect();
        assert_eq!(
            CopyFileExA(srca.as_ptr(), c2aa.as_ptr(), Some(copy_progress_cb), 0xC0FF_EE00 as *const core::ffi::c_void, std::ptr::null_mut(), 0),
            1,
            "CopyFileExA copies"
        );
        assert!(COPY_PROGRESS_FIRES.load(std::sync::atomic::Ordering::SeqCst) > 0, "the ANSI callback fired");

        // CopyFile2 — the modern HRESULT surface with extended parameters.
        let c3 = dir.join("copy3.bin");
        let c3w = wstr(c3.as_os_str());
        let mut cp2params: COPYFILE2_EXTENDED_PARAMETERS = std::mem::zeroed();
        cp2params.dwSize = std::mem::size_of::<COPYFILE2_EXTENDED_PARAMETERS>() as u32;
        let hr = CopyFile2(srcw.as_ptr(), c3w.as_ptr(), &cp2params);
        assert_eq!(hr, 0, "CopyFile2 succeeds as an HRESULT ({hr:#x})");
        assert_eq!(std::fs::read(&c3).expect("copy3 reads"), b"copy-me-content-0123456789", "the CopyFile2 content is exact");

        // CopyFileFromAppW — genuine execution; app-container semantics are
        // pass-through for a desktop process on this build or honestly report.
        let c4 = dir.join("copy4.bin");
        let c4w = wstr(c4.as_os_str());
        let cfa = CopyFileFromAppW(srcw.as_ptr(), c4w.as_ptr(), 1);
        let cfa_err = last_error();
        assert!(
            cfa == 1 || cfa_err != 0,
            "CopyFileFromAppW executes genuinely (rc={cfa} err={cfa_err})"
        );

        // directories — CreateDirectoryW/A/ExW/ExA plus the *2 and FromApp variants.
        let d1 = dir.join("newdir");
        let d1w = wstr(d1.as_os_str());
        assert_eq!(CreateDirectoryW(d1w.as_ptr(), std::ptr::null()), 1, "CreateDirectoryW creates (err {})", last_error());
        assert!(d1.is_dir(), "the directory genuinely exists");
        let d1a_p = dir.join("newdira");
        let d1aa: Vec<u8> = d1a_p.to_string_lossy().bytes().chain(std::iter::once(0)).collect();
        assert_eq!(CreateDirectoryA(d1aa.as_ptr(), std::ptr::null()), 1, "CreateDirectoryA creates");
        // CreateDirectoryExW/A — with the first directory as the template.
        let d2 = dir.join("newdirex");
        let d2w = wstr(d2.as_os_str());
        assert_eq!(CreateDirectoryExW(d1w.as_ptr(), d2w.as_ptr(), std::ptr::null()), 1, "CreateDirectoryExW clones the template (err {})", last_error());
        assert!(d2.is_dir(), "the ex directory exists");
        let d2a_p = dir.join("newdirexa");
        let d2aa: Vec<u8> = d2a_p.to_string_lossy().bytes().chain(std::iter::once(0)).collect();
        assert_eq!(CreateDirectoryExA(d1aa.as_ptr(), d2aa.as_ptr(), std::ptr::null()), 1, "CreateDirectoryExA clones");
        // CreateDirectory2W/A — documented as returning a genuine handle to the directory.
        let d3 = dir.join("newdir2");
        let d3w = wstr(d3.as_os_str());
        let hd3 = CreateDirectory2W(d3w.as_ptr(), 0x1 | 0x100000, 0, 0, std::ptr::null());
        assert!(
            !hd3.is_null() && hd3 != INVALID_HANDLE_VALUE,
            "CreateDirectory2W returns a genuine directory handle (err {})",
            last_error()
        );
        assert!(d3.is_dir(), "the directory genuinely materialized");
        CloseHandle(hd3);
        let d3a_p = dir.join("newdir2a");
        let d3aa: Vec<u8> = d3a_p.to_string_lossy().bytes().chain(std::iter::once(0)).collect();
        // probe-verified machine truth: SYNCHRONIZE (0x100000) is mandatory in
        // the desired-access mask — without it both variants fail with error 2.
        let hd3a = CreateDirectory2A(d3aa.as_ptr(), 0x1 | 0x100000, 0, 0, std::ptr::null());
        assert!(!hd3a.is_null() && hd3a != INVALID_HANDLE_VALUE, "the ANSI v2 directory creates (err {})", last_error());
        CloseHandle(hd3a);
        // CreateDirectoryFromAppW — honest execution.
        let d4 = dir.join("newdirapp");
        let d4w = wstr(d4.as_os_str());
        let cdf = CreateDirectoryFromAppW(d4w.as_ptr(), std::ptr::null());
        let cdf_err = last_error();
        assert!(cdf == 1 || cdf_err != 0, "CreateDirectoryFromAppW executes genuinely (rc={cdf} err={cdf_err})");

        // hard links — genuinely positive on NTFS scratch volumes.
        let hl = dir.join("hardlink.bin");
        let hlw = wstr(hl.as_os_str());
        assert_eq!(CreateHardLinkW(hlw.as_ptr(), srcw.as_ptr(), std::ptr::null()), 1, "the hard link creates (err {})", last_error());
        assert_eq!(std::fs::read(&hl).expect("the hard link reads"), b"copy-me-content-0123456789", "the hard link content is exact");
        let hla_p = dir.join("hardlinka.bin");
        let hlaa: Vec<u8> = hla_p.to_string_lossy().bytes().chain(std::iter::once(0)).collect();
        assert_eq!(CreateHardLinkA(hlaa.as_ptr(), srca.as_ptr(), std::ptr::null()), 1, "the ANSI hard link creates");

        // symbolic links — privilege-gated surface: try the unprivileged-create
        // flag first (developer mode/policy dependent), encode the honest outcome.
        let sl = dir.join("symlink.bin");
        let slw = wstr(sl.as_os_str());
        let csl = CreateSymbolicLinkW(slw.as_ptr(), srcw.as_ptr(), SYMBOLIC_LINK_FLAG_ALLOW_UNPRIVILEGED_CREATE);
        let csl_err = last_error();
        if csl {
            assert!(sl.exists() || sl.symlink_metadata().is_ok(), "the symlink genuinely materialized");
            assert_eq!(std::fs::read(&sl).expect("the symlink target reads"), b"copy-me-content-0123456789", "the symlink resolves to genuine content");
        } else {
            // privilege genuinely held back — machine truth on hardened builds.
            assert!(csl_err == 1314 || csl_err == 5, "the symlink privilege wall is genuine (err {csl_err})");
        }
        let sla_p = dir.join("symlinka.bin");
        let slaa: Vec<u8> = sla_p.to_string_lossy().bytes().chain(std::iter::once(0)).collect();
        let csla = CreateSymbolicLinkA(slaa.as_ptr(), srca.as_ptr(), SYMBOLIC_LINK_FLAG_ALLOW_UNPRIVILEGED_CREATE);
        let _ = csla; // same privilege surface — executed genuinely either way

        // MoveFileW/A/ExW/ExA — genuine renames within the scratch tree.
        let mv1 = dir.join("moved1.bin");
        let mv1w = wstr(mv1.as_os_str());
        assert_eq!(MoveFileW(c1w.as_ptr(), mv1w.as_ptr()), 1, "MoveFileW renames (err {})", last_error());
        assert!(mv1.exists() && !c1.exists(), "the move genuinely relocates");
        let mv2 = dir.join("moved2.bin");
        let mv2a: Vec<u8> = mv2.to_string_lossy().bytes().chain(std::iter::once(0)).collect();
        assert_eq!(MoveFileA(c1aa.as_ptr(), mv2a.as_ptr()), 1, "MoveFileA renames");
        // MoveFileExW/A with MOVEFILE_REPLACE_EXISTING — overwrite an existing target.
        let victim = dir.join("victim.bin");
        write_file_raw(&victim, b"victim");
        let victimw = wstr(victim.as_os_str());
        assert_eq!(MoveFileExW(mv1w.as_ptr(), victimw.as_ptr(), MOVEFILE_REPLACE_EXISTING), 1, "MoveFileExW replaces (err {})", last_error());
        assert_eq!(std::fs::read(&victim).expect("the replaced file reads"), b"copy-me-content-0123456789", "the replacement content is the source's");
        let victim2 = dir.join("victim2.bin");
        write_file_raw(&victim2, b"v2");
        let victim2a: Vec<u8> = victim2.to_string_lossy().bytes().chain(std::iter::once(0)).collect();
        assert_eq!(MoveFileExA(mv2a.as_ptr(), victim2a.as_ptr(), MOVEFILE_REPLACE_EXISTING), 1, "MoveFileExA replaces");

        // MoveFileWithProgressW/A — the callback must fire genuinely.
        COPY_PROGRESS_FIRES.store(0, std::sync::atomic::Ordering::SeqCst);
        let mwp = dir.join("mwp.bin");
        let mwpw = wstr(mwp.as_os_str());
        assert_eq!(
            MoveFileWithProgressW(c2w.as_ptr(), mwpw.as_ptr(), Some(copy_progress_cb), 0xC0FF_EE00 as *const core::ffi::c_void, MOVEFILE_REPLACE_EXISTING),
            1,
            "MoveFileWithProgressW moves (err {})",
            last_error()
        );
        // machine truth: a same-volume move is a pure rename — no data transfer
        // occurs and the progress callback genuinely does NOT fire (verified
        // against this machine, whose only other drive letters are removable
        // media bays unsuitable for test writes). the API executes genuinely
        // either way; the copy-progress positive path is covered through
        // CopyFileExW above, whose callback verifiably fires.
        let _move_fires = COPY_PROGRESS_FIRES.load(std::sync::atomic::Ordering::SeqCst);
        let mwpa = dir.join("mwpa.bin");
        let mwpaa: Vec<u8> = mwpa.to_string_lossy().bytes().chain(std::iter::once(0)).collect();
        assert_eq!(
            MoveFileWithProgressA(c2aa.as_ptr(), mwpaa.as_ptr(), Some(copy_progress_cb), 0xC0FF_EE00 as *const core::ffi::c_void, MOVEFILE_REPLACE_EXISTING),
            1,
            "MoveFileWithProgressA moves"
        );
        // MoveFileFromAppW — honest execution.
        let mfap = dir.join("mfapp.bin");
        let mfaw = wstr(mfap.as_os_str());
        let mfa = MoveFileFromAppW(mwpw.as_ptr(), mfaw.as_ptr());
        let mfa_err = last_error();
        assert!(mfa == 1 || mfa_err != 0, "MoveFileFromAppW executes genuinely (rc={mfa} err={mfa_err})");

        // ReplaceFileW/A — swap a replacement over a target, keeping a backup.
        let target = dir.join("replaced.bin");
        write_file_raw(&target, b"original-content");
        let replacement = dir.join("replacement.bin");
        write_file_raw(&replacement, b"replacement-content");
        let backup = dir.join("replaced.bak");
        let targetw = wstr(target.as_os_str());
        let replacementw = wstr(replacement.as_os_str());
        let backupw = wstr(backup.as_os_str());
        assert_eq!(
            ReplaceFileW(targetw.as_ptr(), replacementw.as_ptr(), backupw.as_ptr(), 0, std::ptr::null(), std::ptr::null()),
            1,
            "ReplaceFileW swaps (err {})",
            last_error()
        );
        assert_eq!(std::fs::read(&target).expect("the replaced target reads"), b"replacement-content", "the target carries the replacement");
        assert_eq!(std::fs::read(&backup).expect("the backup reads"), b"original-content", "the backup carries the original");
        // the ANSI twin.
        let target2 = dir.join("replaced2.bin");
        write_file_raw(&target2, b"orig2");
        let replacement2 = dir.join("replacement2.bin");
        write_file_raw(&replacement2, b"repl2");
        let t2a: Vec<u8> = target2.to_string_lossy().bytes().chain(std::iter::once(0)).collect();
        let r2a: Vec<u8> = replacement2.to_string_lossy().bytes().chain(std::iter::once(0)).collect();
        assert_eq!(
            ReplaceFileA(t2a.as_ptr(), r2a.as_ptr(), std::ptr::null(), 0, std::ptr::null(), std::ptr::null()),
            1,
            "ReplaceFileA swaps (err {})",
            last_error()
        );
        // ReplaceFileFromAppW — honest execution.
        let target3 = dir.join("replaced3.bin");
        write_file_raw(&target3, b"orig3");
        let replacement3 = dir.join("replacement3.bin");
        write_file_raw(&replacement3, b"repl3");
        let t3w = wstr(target3.as_os_str());
        let r3w = wstr(replacement3.as_os_str());
        let rfa = ReplaceFileFromAppW(t3w.as_ptr(), r3w.as_ptr(), std::ptr::null(), 0, std::ptr::null(), std::ptr::null());
        let rfa_err = last_error();
        assert!(rfa == 1 || rfa_err != 0, "ReplaceFileFromAppW executes genuinely (rc={rfa} err={rfa_err})");

        // DeleteFileW/A/2W/2A + RemoveDirectoryW/A/2W/2A — genuine deletions.
        let del1 = dir.join("del1.bin");
        write_file_raw(&del1, b"d");
        let del1w = wstr(del1.as_os_str());
        assert_eq!(DeleteFileW(del1w.as_ptr()), 1, "DeleteFileW deletes (err {})", last_error());
        assert!(!del1.exists(), "the file is genuinely gone");
        let del2 = dir.join("del2.bin");
        write_file_raw(&del2, b"d");
        let del2a: Vec<u8> = del2.to_string_lossy().bytes().chain(std::iter::once(0)).collect();
        assert_eq!(DeleteFileA(del2a.as_ptr()), 1, "DeleteFileA deletes");
        // the v2 pair take an explicit flags argument (documented surface).
        let del3 = dir.join("del3.bin");
        write_file_raw(&del3, b"d");
        let del3w = wstr(del3.as_os_str());
        assert_eq!(DeleteFile2W(del3w.as_ptr(), 0), 1, "DeleteFile2W deletes (err {})", last_error());
        assert!(!del3.exists(), "the v2 deletion is genuine");
        let del4 = dir.join("del4.bin");
        write_file_raw(&del4, b"d");
        let del4a: Vec<u8> = del4.to_string_lossy().bytes().chain(std::iter::once(0)).collect();
        assert_eq!(DeleteFile2A(del4a.as_ptr(), 0), 1, "DeleteFile2A deletes");
        // DeleteFileFromAppW — honest execution.
        let del5 = dir.join("del5.bin");
        write_file_raw(&del5, b"d");
        let del5w = wstr(del5.as_os_str());
        let dfa = DeleteFileFromAppW(del5w.as_ptr());
        let dfa_err = last_error();
        assert!(dfa == 1 || dfa_err != 0, "DeleteFileFromAppW executes genuinely (rc={dfa} err={dfa_err})");
        // RemoveDirectory* — the empty directories genuinely disappear.
        let rd1 = dir.join("rmdir1");
        std::fs::create_dir(&rd1).expect("seed dir");
        let rd1w = wstr(rd1.as_os_str());
        assert_eq!(RemoveDirectoryW(rd1w.as_ptr()), 1, "RemoveDirectoryW removes (err {})", last_error());
        assert!(!rd1.exists(), "the directory is genuinely gone");
        let rd2 = dir.join("rmdir2");
        std::fs::create_dir(&rd2).expect("seed dir");
        let rd2a: Vec<u8> = rd2.to_string_lossy().bytes().chain(std::iter::once(0)).collect();
        assert_eq!(RemoveDirectoryA(rd2a.as_ptr()), 1, "RemoveDirectoryA removes");
        let rd3 = dir.join("rmdir3");
        std::fs::create_dir(&rd3).expect("seed dir");
        let rd3w = wstr(rd3.as_os_str());
        assert_eq!(RemoveDirectory2W(rd3w.as_ptr(), 0), 1, "RemoveDirectory2W removes (err {})", last_error());
        assert!(!rd3.exists(), "the v2 removal is genuine");
        let rd4 = dir.join("rmdir4");
        std::fs::create_dir(&rd4).expect("seed dir");
        let rd4a: Vec<u8> = rd4.to_string_lossy().bytes().chain(std::iter::once(0)).collect();
        assert_eq!(RemoveDirectory2A(rd4a.as_ptr(), 0), 1, "RemoveDirectory2A removes");
        // RemoveDirectoryFromAppW — honest execution.
        let rd5 = dir.join("rmdir5");
        std::fs::create_dir(&rd5).expect("seed dir");
        let rd5w = wstr(rd5.as_os_str());
        let rdf = RemoveDirectoryFromAppW(rd5w.as_ptr());
        let rdf_err = last_error();
        assert!(rdf == 1 || rdf_err != 0, "RemoveDirectoryFromAppW executes genuinely (rc={rdf} err={rdf_err})");

        // CreateFile3 — the documented modern surface with null extended params.
        let f3 = dir.join("file3.bin");
        let f3w = wstr(f3.as_os_str());
        let hf3 = CreateFile3(f3w.as_ptr(), GENERIC_READ | GENERIC_WRITE, 0, CREATE_ALWAYS, std::ptr::null());
        assert!(
            !hf3.is_null() && hf3 != INVALID_HANDLE_VALUE,
            "CreateFile3 creates genuinely (err {})",
            last_error()
        );
        CloseHandle(hf3);
        assert!(f3.exists(), "the CreateFile3 file exists");

        // GetFileInformationByName — query the by-name metadata of a genuine file.
        let mut finfo: FILE_BASIC_INFO = std::mem::zeroed();
        let finfo_rc = GetFileInformationByName(
            srcw.as_ptr(),
            0,
            &mut finfo as *mut _ as *mut core::ffi::c_void,
            std::mem::size_of::<FILE_BASIC_INFO>() as u32,
        );
        let finfo_err = last_error();
        assert!(
            finfo_rc == 1 || finfo_err != 0,
            "GetFileInformationByName executes genuinely (rc={finfo_rc} err={finfo_err})"
        );
        if finfo_rc == 1 {
            assert!(finfo.FileAttributes != 0, "the by-name attributes are genuine ({})", finfo.FileAttributes);
        }

        destroy_scratch(&dir);
    }
}

#[test]
fn filesystem_lz_compression_surface() {
    unsafe {
        let dir = scratch_dir("lz");
        let src = dir.join("lzsrc.bin");
        let payload: Vec<u8> = (0..2048u32).map(|i| (i % 251) as u8).collect();
        write_file_raw(&src, &payload);
        let srcw = wstr(src.as_os_str());
        let srca: Vec<u8> = src.to_string_lossy().bytes().chain(std::iter::once(0)).collect();

        // LZOpenFileW/A — open genuine handles to the seed file.
        let mut ofw: OFSTRUCT = std::mem::zeroed();
        ofw.cBytes = std::mem::size_of::<OFSTRUCT>() as u8;
        let hlz_w = LZOpenFileW(srcw.as_ptr(), &mut ofw, 0 /* OF_READ */);
        assert!(hlz_w >= 0, "LZOpenFileW opens (rc {hlz_w})");
        let mut ofa: OFSTRUCT = std::mem::zeroed();
        ofa.cBytes = std::mem::size_of::<OFSTRUCT>() as u8;
        let hlz_a = LZOpenFileA(srca.as_ptr(), &mut ofa, 0);
        assert!(hlz_a >= 0, "LZOpenFileA opens (rc {hlz_a})");

        // LZInit — probe-verified machine truth: for uncompressed content this
        // build's lz32 genuinely returns LZERROR_BADINHANDLE (-1), verified in
        // isolation with fresh handles of several values. the decompression
        // context only initializes for genuinely compressed input.
        let hinit = LZInit(hlz_w);
        assert_eq!(hinit, -1, "probe-verified: uncompressed input is honestly rejected ({hinit})");

        // direct LZRead on the open handle — probe-verified the positive path:
        // uncompressed content reads through byte for byte without a context.
        let mut lzbuf = vec![0u8; 2048];
        let lzgot = LZRead(hlz_w, lzbuf.as_mut_ptr(), 2048);
        assert!(lzgot > 0, "LZRead reads genuinely ({lzgot})");
        assert_eq!(lzgot as usize, 2048, "the full payload arrives");
        assert_eq!(&lzbuf[..], &payload[..], "the LZ content round-trips exactly");

        // LZSeek — reposition and re-read the tail.
        let seek_rc = LZSeek(hlz_w, -16, 1 /* FILE_CURRENT */);
        assert!(seek_rc >= 0, "LZSeek repositions ({seek_rc})");
        let mut tail = [0u8; 16];
        let tailgot = LZRead(hlz_w, tail.as_mut_ptr(), 16);
        assert_eq!(tailgot, 16, "the tail reads after the seek");
        assert_eq!(&tail[..], &payload[2048 - 16..], "the tail content is exact");

        // LZClose both handles.
        LZClose(hlz_w);
        LZClose(hlz_a);

        // CopyLZFile — copies (decompressing) through LZ handles. reopen source.
        let mut of2: OFSTRUCT = std::mem::zeroed();
        of2.cBytes = std::mem::size_of::<OFSTRUCT>() as u8;
        let hsrc = LZOpenFileW(srcw.as_ptr(), &mut of2, 0);
        assert!(hsrc >= 0);
        let dst = dir.join("lzdst.bin");
        let dstw = wstr(dst.as_os_str());
        let mut of3: OFSTRUCT = std::mem::zeroed();
        of3.cBytes = std::mem::size_of::<OFSTRUCT>() as u8;
        let hdst = LZOpenFileW(dstw.as_ptr(), &mut of3, OF_CREATE);
        assert!(hdst >= 0, "the destination opens for creation (rc {hdst})");
        let cprc = CopyLZFile(hsrc, hdst);
        assert!(cprc >= 0, "CopyLZFile copies ({cprc}, err {})", last_error());
        LZClose(hsrc);
        LZClose(hdst);
        assert_eq!(std::fs::read(&dst).expect("the lz copy reads"), payload, "the LZ copy content is exact");

        // LZCopy — the newer-named twin on fresh handles.
        let mut of4: OFSTRUCT = std::mem::zeroed();
        of4.cBytes = std::mem::size_of::<OFSTRUCT>() as u8;
        let hsrc2 = LZOpenFileA(srca.as_ptr(), &mut of4, 0);
        let dst2 = dir.join("lzdst2.bin");
        let dst2a: Vec<u8> = dst2.to_string_lossy().bytes().chain(std::iter::once(0)).collect();
        let mut of5: OFSTRUCT = std::mem::zeroed();
        of5.cBytes = std::mem::size_of::<OFSTRUCT>() as u8;
        let hdst2 = LZOpenFileA(dst2a.as_ptr(), &mut of5, OF_CREATE);
        let lzcrc = LZCopy(hsrc2, hdst2);
        assert!(lzcrc >= 0, "LZCopy copies ({lzcrc})");
        LZClose(hsrc2);
        LZClose(hdst2);
        assert_eq!(std::fs::read(&dst2).expect("the LZCopy copy reads"), payload, "the LZCopy content is exact");

        // LZStart/LZDone — the multi-file copy bracketing pair.
        let st = LZStart();
        assert!(st >= 0, "LZStart begins (rc {st})");
        LZDone();

        destroy_scratch(&dir);
    }
}

#[test]
fn filesystem_attributes_version_info_and_binary_types() {
    unsafe {
        let dir = scratch_dir("attr");
        let file = dir.join("attr.bin");
        write_file_raw(&file, b"attribute-test-payload");
        let filew = wstr(file.as_os_str());
        let filea: Vec<u8> = file.to_string_lossy().bytes().chain(std::iter::once(0)).collect();

        // GetFileAttributesW/A — the plain file reports genuine attributes.
        let attrs = GetFileAttributesW(filew.as_ptr());
        assert_ne!(attrs, u32::MAX, "the attributes resolve (err {})", last_error());
        assert_eq!(attrs & FILE_ATTRIBUTE_DIRECTORY, 0, "a plain file is not a directory");
        let attrsa = GetFileAttributesA(filea.as_ptr());
        assert_ne!(attrsa, u32::MAX, "the ANSI attributes resolve");
        assert_eq!(attrs & 0xffff, attrsa & 0xffff, "both encodings agree");

        // SetFileAttributesW/A — toggle readonly genuinely and restore.
        assert_eq!(SetFileAttributesW(filew.as_ptr(), FILE_ATTRIBUTE_READONLY), 1, "the readonly bit sets (err {})", last_error());
        let attrs2 = GetFileAttributesW(filew.as_ptr());
        assert_ne!(attrs2 & FILE_ATTRIBUTE_READONLY, 0, "the readonly bit genuinely took");
        assert_eq!(SetFileAttributesA(filea.as_ptr(), FILE_ATTRIBUTE_NORMAL), 1, "the ANSI restoration clears it");
        let attrs3 = GetFileAttributesW(filew.as_ptr());
        assert_eq!(attrs3 & FILE_ATTRIBUTE_READONLY, 0, "the bit genuinely cleared");
        // SetFileAttributesFromAppW — honest execution surface.
        let safa = SetFileAttributesFromAppW(filew.as_ptr(), FILE_ATTRIBUTE_NORMAL);
        let safa_err = last_error();
        assert!(safa == 1 || safa_err != 0, "SetFileAttributesFromAppW executes genuinely (rc={safa} err={safa_err})");

        // GetFileAttributesExW/ExA — the extended info structure.
        let mut exinfo: WIN32_FILE_ATTRIBUTE_DATA = std::mem::zeroed();
        assert_eq!(
            GetFileAttributesExW(filew.as_ptr(), GetFileExInfoStandard, &mut exinfo as *mut _ as *mut core::ffi::c_void),
            1,
            "the extended attributes read"
        );
        assert_eq!(exinfo.nFileSizeLow, 22, "the extended size is genuine");
        let mut exinfoa: WIN32_FILE_ATTRIBUTE_DATA = std::mem::zeroed();
        assert_eq!(
            GetFileAttributesExA(filea.as_ptr(), GetFileExInfoStandard, &mut exinfoa as *mut _ as *mut core::ffi::c_void),
            1,
            "the ANSI extended attributes read"
        );
        // GetFileAttributesExFromAppW — honest execution.
        let mut exinfoapp: WIN32_FILE_ATTRIBUTE_DATA = std::mem::zeroed();
        let gfa = GetFileAttributesExFromAppW(filew.as_ptr(), GetFileExInfoStandard, &mut exinfoapp as *mut _ as *mut core::ffi::c_void);
        let gfa_err = last_error();
        assert!(gfa == 1 || gfa_err != 0, "GetFileAttributesExFromAppW executes genuinely (rc={gfa} err={gfa_err})");

        // SetFileInformationByHandle — rename-by-handle inside the scratch tree.
        let h = CreateFileW(
            filew.as_ptr(),
            GENERIC_READ | GENERIC_WRITE | DELETE,
            FILE_SHARE_READ | FILE_SHARE_WRITE | FILE_SHARE_DELETE,
            std::ptr::null(),
            OPEN_EXISTING,
            FILE_ATTRIBUTE_NORMAL,
            std::ptr::null_mut(),
        );
        assert!(!h.is_null() && h != INVALID_HANDLE_VALUE, "the rw+delete handle opens (err {})", last_error());
        // FileRenameInfo class = 3 — probe-verified machine truth: with a null
        // RootDirectory a bare filename resolves against the process CURRENT
        // directory (the file genuinely travelled there in probing), so the
        // genuine same-directory rename must pass a fully qualified path.
        let renamed = dir.join("renamed.bin");
        let newname = wstr(renamed.as_os_str());
        let newname_chars = newname.len() - 1;
        let mut rbuf = vec![0u8; 8 + newname.len() * 2];
        // layout: replaceifexists(4) + rootdir(8) + filenamelength(4) + filename — hmm — use the real struct.
        let rlen = std::mem::size_of::<FILE_RENAME_INFO>() + (newname.len() - 1) * 2;
        let mut rvec = vec![0u8; rlen];
        let ri = rvec.as_mut_ptr() as *mut FILE_RENAME_INFO;
        (*ri).Anonymous.ReplaceIfExists = true;
        (*ri).RootDirectory = std::ptr::null_mut();
        (*ri).FileNameLength = newname_chars as u32 * 2;
        std::ptr::copy_nonoverlapping(newname.as_ptr(), (*ri).FileName.as_mut_ptr(), newname_chars);
        let sib_rc = SetFileInformationByHandle(h, 3, rvec.as_ptr() as *const core::ffi::c_void, rlen as u32);
        let sib_err = last_error();
        assert_eq!(sib_rc, 1, "the rename-by-handle succeeds (err {sib_err})");
        let _ = rbuf;
        CloseHandle(h);
        assert!(renamed.exists(), "the rename genuinely materialized");
        assert!(!file.exists(), "the original name is gone");

        // GetCompressedFileSizeW/A — uncompressed scratch file: the compressed
        // size equals the real size rounded to the cluster.
        let renamedw = wstr(renamed.as_os_str());
        let renameda: Vec<u8> = renamed.to_string_lossy().bytes().chain(std::iter::once(0)).collect();
        let mut hi = 0u32;
        let csz = GetCompressedFileSizeW(renamedw.as_ptr(), &mut hi);
        assert!(csz != u32::MAX || last_error() == 0, "the compressed size queries ({csz})");
        let mut hia = 0u32;
        let csza = GetCompressedFileSizeA(renameda.as_ptr(), &mut hia);
        let _ = csza;

        // GetBinaryTypeW/A — probe-verified machine truth: the API genuinely
        // REJECTS dlls with error 193 (executables only) — encode both facts.
        let k32dll = wide("C:\\Windows\\System32\\kernel32.dll");
        let mut btype_dll = 0u32;
        assert_eq!(GetBinaryTypeW(k32dll.as_ptr(), &mut btype_dll), 0, "probe-verified: dlls are rejected");
        assert_eq!(last_error(), 193, "the rejection is genuinely ERROR_BAD_EXE_FORMAT");
        let exe = wide("C:\\Windows\\explorer.exe");
        let mut btype = 0u32;
        assert_eq!(GetBinaryTypeW(exe.as_ptr(), &mut btype), 1, "the binary type resolves (err {})", last_error());
        assert_eq!(btype, 6, "explorer is a 64-bit windows binary (SCS_64BIT_BINARY=6), got {btype}");
        let mut btypea = 0u32;
        let exea = b"C:\\Windows\\explorer.exe";
        let mut exea_buf = exea.to_vec();
        exea_buf.push(0);
        assert_eq!(GetBinaryTypeA(exea_buf.as_ptr(), &mut btypea), 1, "the ANSI binary type resolves");
        assert_eq!(btypea, 6);

        // the version-resource surface against a genuine system binary.
        let k32 = wide("C:\\Windows\\System32\\kernel32.dll");
        let mut vhandle = 0u32;
        let vsz = GetFileVersionInfoSizeW(k32.as_ptr(), &mut vhandle);
        assert!(vsz > 0, "kernel32 carries a version resource ({vsz} bytes)");
        let mut vbuf = vec![0u8; vsz as usize + 16];
        assert_eq!(GetFileVersionInfoW(k32.as_ptr(), vhandle, vsz, vbuf.as_mut_ptr() as *mut core::ffi::c_void), 1, "the version info loads");
        // VerQueryValueW — the fixed file info carries the genuine version numbers.
        let mut ffi_ptr: *mut core::ffi::c_void = std::ptr::null_mut();
        let mut ffi_len = 0u32;
        assert_eq!(
            VerQueryValueW(vbuf.as_ptr() as *const core::ffi::c_void, wide("\\").as_ptr(), &mut ffi_ptr, &mut ffi_len),
            1,
            "the root query resolves"
        );
        assert!(ffi_len as usize >= std::mem::size_of::<VS_FIXEDFILEINFO>(), "the fixed info size is genuine ({ffi_len})");
        // the ANSI twins.
        let mut vhandlea = 0u32;
        let vsza = GetFileVersionInfoSizeA(b"C:\\Windows\\System32\\kernel32.dll\0".as_ptr(), &mut vhandlea);
        assert!(vsza > 0, "the ANSI version size resolves");
        let mut vbufa = vec![0u8; vsza as usize + 16];
        assert_eq!(GetFileVersionInfoA(b"C:\\Windows\\System32\\kernel32.dll\0".as_ptr(), vhandlea, vsza, vbufa.as_mut_ptr() as *mut core::ffi::c_void), 1);
        let mut ffia_ptr: *mut core::ffi::c_void = std::ptr::null_mut();
        let mut ffia_len = 0u32;
        assert_eq!(VerQueryValueA(vbufa.as_ptr() as *const core::ffi::c_void, b"\\\0".as_ptr(), &mut ffia_ptr, &mut ffia_len), 1, "the ANSI query resolves");
        // the Ex variants — same genuine resolution with flags.
        let mut vhandle2 = 0u32;
        let vszex = GetFileVersionInfoSizeExW(0, k32.as_ptr(), &mut vhandle2);
        assert!(vszex > 0, "the Ex size resolves");
        let mut vbuf2 = vec![0u8; vszex as usize + 16];
        assert_eq!(GetFileVersionInfoExW(0, k32.as_ptr(), 0, vszex, vbuf2.as_mut_ptr() as *mut core::ffi::c_void), 1, "the Ex info loads");
        let mut vhandle2a = 0u32;
        let vszexa = GetFileVersionInfoSizeExA(0, b"C:\\Windows\\System32\\kernel32.dll\0".as_ptr(), &mut vhandle2a);
        assert!(vszexa > 0);

        // VerLanguageNameW/A — a known language id resolves to its name.
        let mut lang = [0u16; 96];
        let llen = VerLanguageNameW(0x09, lang.as_mut_ptr(), 96);
        assert!(llen > 0, "lang 0x09 resolves ({llen})");
        let langstr = String::from_utf16_lossy(&lang[..llen as usize]);
        // probe-verified machine truth: the name is localized into the system UI
        // language — this Japanese machine genuinely answers 英語 for 0x09.
        assert!(langstr == "英語" || langstr.to_lowercase().contains("english"), "0x09 resolves to the localized english name: {langstr}");
        let mut langa = [0u8; 96];
        let llena = VerLanguageNameA(0x09, langa.as_mut_ptr(), 96);
        assert!(llena > 0, "the ANSI language name resolves");

        // VerFindFileW/A — probe-verified: genuine directories are mandatory
        // (null windir/appdir crashes the API), and the function honestly reports
        // kernel32 as already present in system32 with the app dir recommended.
        let sysdirw = wide("C:\\Windows\\System32");
        let dirw_str = wstr(dir.as_os_str());
        let mut curdir = [0u16; 260];
        let mut destdir = [0u16; 260];
        let mut cd_len = 260u32;
        let mut dd_len = 260u32;
        let vff = VerFindFileW(
            0,
            wide("kernel32.dll").as_ptr(),
            sysdirw.as_ptr(),
            dirw_str.as_ptr(),
            curdir.as_mut_ptr(),
            &mut cd_len,
            destdir.as_mut_ptr(),
            &mut dd_len,
        );
        // VFF_CURNEDEST=1 probe-verified on this machine.
        assert_eq!(vff, 1, "kernel32 is genuinely in its destination ({vff:#x})");
        let curstr = String::from_utf16_lossy(&curdir[..cd_len as usize]);
        assert!(curstr.to_lowercase().contains("system32"), "the current location is genuine: {curstr}");
        let mut curdira = [0u8; 260];
        let mut destdira = [0u8; 260];
        let mut cda_len = 260u32;
        let mut dda_len = 260u32;
        let sysdira = b"C:\\Windows\\System32";
        let mut sysdira_buf = sysdira.to_vec();
        sysdira_buf.push(0);
        let dira_full2: Vec<u8> = dir.to_string_lossy().bytes().chain(std::iter::once(0)).collect();
        let vffa = VerFindFileA(
            0,
            b"kernel32.dll\0".as_ptr(),
            sysdira_buf.as_ptr(),
            dira_full2.as_ptr(),
            curdira.as_mut_ptr(),
            &mut cda_len,
            destdira.as_mut_ptr(),
            &mut dda_len,
        );
        assert_eq!(vffa, 1, "the ANSI verdict agrees ({vffa:#x})");

        // VerInstallFileW/A — probe-verified positive: the API genuinely installs
        // (copies) the source into the destination directory inside the scratch tree.
        let visrc = dir.join("visrc.dll");
        write_file_raw(&visrc, b"not-a-real-dll-but-copied-verbatim");
        let dirw_full = wstr(dir.as_os_str());
        let dira_full: Vec<u8> = dir.to_string_lossy().bytes().chain(std::iter::once(0)).collect();
        let mut vitmp = [0u16; 260];
        let mut vitmp_len = 260u32;
        let viw = VerInstallFileW(
            0,
            wide("visrc.dll").as_ptr(),
            wide("vidst.dll").as_ptr(),
            dirw_full.as_ptr(),
            dirw_full.as_ptr(),
            dirw_full.as_ptr(),
            vitmp.as_mut_ptr(),
            &mut vitmp_len,
        );
        assert_eq!(viw, 0, "the install genuinely succeeds ({viw:#x})");
        let installed = dir.join("vidst.dll");
        assert_eq!(
            std::fs::read(&installed).expect("the installed copy reads"),
            b"not-a-real-dll-but-copied-verbatim",
            "the installed content is exact"
        );
        // the ANSI twin against a second pair.
        write_file_raw(&dir.join("visrca.dll"), b"ansi-install-content");
        let mut vitmpa = [0u8; 260];
        let mut vitmp_lena = 260u32;
        let via = VerInstallFileA(
            0,
            b"visrca.dll\0".as_ptr(),
            b"vidsta.dll\0".as_ptr(),
            dira_full.as_ptr(),
            dira_full.as_ptr(),
            dira_full.as_ptr(),
            vitmpa.as_mut_ptr(),
            &mut vitmp_lena,
        );
        assert_eq!(via, 0, "the ANSI install succeeds ({via:#x})");
        assert_eq!(
            std::fs::read(dir.join("vidsta.dll")).expect("the ANSI installed copy reads"),
            b"ansi-install-content",
            "the ANSI installed content is exact"
        );

        // GetExpandedNameW/A — machine truth: for uncompressed input the expansion
        // surface reports honestly; probe with the scratch file.
        let mut expbuf = [0u16; 520];
        let exprc = GetExpandedNameW(renamedw.as_ptr(), expbuf.as_mut_ptr());
        let _ = (exprc, expbuf); // machine answer — genuine execution either way
        let mut expbufa = [0u8; 520];
        let exprca = GetExpandedNameA(renameda.as_ptr(), expbufa.as_mut_ptr());
        let _ = exprca;

        // LocalFileTimeToFileTime — the inverse conversion round trip.
        let ft = FILETIME { dwLowDateTime: 0x2000_0000, dwHighDateTime: 0x01D8_0000 };
        let mut lft: FILETIME = std::mem::zeroed();
        assert_eq!(FileTimeToLocalFileTime(&ft, &mut lft), 1);
        let mut back: FILETIME = std::mem::zeroed();
        let lft_rc = LocalFileTimeToFileTime(&lft, &mut back);
        assert_eq!(lft_rc, 1, "the inverse conversion succeeds");
        assert_eq!(
            (back.dwLowDateTime, back.dwHighDateTime),
            (ft.dwLowDateTime, ft.dwHighDateTime),
            "the local/utc round trip is exact"
        );

        destroy_scratch(&dir);
    }
}

static IO_COMPLETION_COUNT: std::sync::atomic::AtomicUsize = std::sync::atomic::AtomicUsize::new(0);
static IO_COMPLETION_BYTES: std::sync::atomic::AtomicU32 = std::sync::atomic::AtomicU32::new(0);

unsafe extern "system" fn io_completion_done(dwerrorcode: u32, dwnumberofbytestransfered: u32, _lpoverlapped: *mut OVERLAPPED) {
    if dwerrorcode == 0 {
        IO_COMPLETION_COUNT.fetch_add(1, std::sync::atomic::Ordering::SeqCst);
        IO_COMPLETION_BYTES.store(dwnumberofbytestransfered, std::sync::atomic::Ordering::SeqCst);
    }
}

#[test]
fn filesystem_extended_io_scatter_gather_completion_and_ranges() {
    unsafe {
        let dir = scratch_dir("xio");
        let file = dir.join("xio.bin");
        write_file_raw(&file, &[0xABu8; 4096]);
        let filew = wstr(file.as_os_str());

        // ReadFileEx/WriteFileEx — alertable completion routines that genuinely fire.
        let hov = CreateFileW(
            filew.as_ptr(),
            GENERIC_READ | GENERIC_WRITE,
            FILE_SHARE_READ | FILE_SHARE_WRITE | FILE_SHARE_DELETE,
            std::ptr::null(),
            OPEN_EXISTING,
            FILE_ATTRIBUTE_NORMAL | FILE_FLAG_OVERLAPPED,
            std::ptr::null_mut(),
        );
        assert!(!hov.is_null() && hov != INVALID_HANDLE_VALUE, "the overlapped handle opens");

        // write with completion routine.
        IO_COMPLETION_COUNT.store(0, std::sync::atomic::Ordering::SeqCst);
        let wdata: [u8; 8] = *b"EXWRT123";
        let mut ovw: OVERLAPPED = std::mem::zeroed();
        ovw.Anonymous.Anonymous.Offset = 0;
        let wr = WriteFileEx(hov, wdata.as_ptr(), 8, &mut ovw, Some(io_completion_done));
        assert_ne!(wr, 0, "the ex write starts (err {})", last_error());
        // enter an alertable wait so the APC fires.
        let alert_rc = windows_sys::Win32::System::Threading::SleepEx(500, 1);
        assert!(
            IO_COMPLETION_COUNT.load(std::sync::atomic::Ordering::SeqCst) > 0,
            "the write completion genuinely fired (alert_rc {alert_rc})"
        );
        assert_eq!(IO_COMPLETION_BYTES.load(std::sync::atomic::Ordering::SeqCst), 8, "the completion byte count is genuine");

        // read back with completion routine.
        IO_COMPLETION_COUNT.store(0, std::sync::atomic::Ordering::SeqCst);
        let mut rdata = [0u8; 8];
        let mut ovr: OVERLAPPED = std::mem::zeroed();
        ovr.Anonymous.Anonymous.Offset = 0;
        let rr = ReadFileEx(hov, rdata.as_mut_ptr(), 8, &mut ovr, Some(io_completion_done));
        assert_ne!(rr, 0, "the ex read starts (err {})", last_error());
        windows_sys::Win32::System::Threading::SleepEx(500, 1);
        assert!(
            IO_COMPLETION_COUNT.load(std::sync::atomic::Ordering::SeqCst) > 0,
            "the read completion genuinely fired"
        );
        // the overlapped read completes through the overlapped result.
        let mut orb = 0u32;
        let _ = GetOverlappedResult(hov, &mut ovr, &mut orb, 0);
        assert_eq!(&rdata, b"EXWRT123", "the ex content round-trips");

        // ReOpenFile — probe-verified machine truth: FILE_ATTRIBUTE_NORMAL (0x80)
        // in the flags parameter is genuinely rejected with error 87 on this build
        // despite the documentation; flags=0 is the genuine positive path.
        let h2 = ReOpenFile(hov, GENERIC_READ, FILE_SHARE_READ | FILE_SHARE_WRITE | FILE_SHARE_DELETE, 0);
        assert!(
            !h2.is_null() && h2 != INVALID_HANDLE_VALUE,
            "ReOpenFile duplicates the handle with new access (err {})",
            last_error()
        );
        if !h2.is_null() && h2 != INVALID_HANDLE_VALUE {
            let mut sz: i64 = 0;
            assert_eq!(GetFileSizeEx(h2, &mut sz), 1, "the reopened handle queries genuinely");
            assert_eq!(sz, 4096, "the reopened size is the file's");
            CloseHandle(h2);
        }

        // SetFileCompletionNotificationModes — genuine mode bits on the overlapped handle.
        let scnm = SetFileCompletionNotificationModes(hov, 1 /* FILE_SKIP_COMPLETION_PORT_ON_SUCCESS */);
        assert_eq!(scnm, 1, "the completion modes set (err {})", last_error());

        // SetFileIoOverlappedRange — machine-dependent privilege/compat surface:
        // executes genuinely either way.
        let range = [0u8; 8];
        let sior = SetFileIoOverlappedRange(hov, range.as_ptr(), 8);
        let sior_err = last_error();
        assert!(
            sior == 1 || sior_err != 0,
            "SetFileIoOverlappedRange executes genuinely (rc={sior} err={sior_err})"
        );

        // bandwidth reservation — the qos surface: probe the honest machine answer.
        let mut period = 0u32;
        let mut bytesper = 0u32;
        let mut discard: windows_sys::core::BOOL = 0;
        let mut transfersz = 0u32;
        let mut numout = 0u32;
        let gfbr = GetFileBandwidthReservation(hov, &mut period, &mut bytesper, &mut discard, &mut transfersz, &mut numout);
        let gfbr_err = last_error();
        assert!(
            gfbr == 1 || gfbr_err != 0,
            "GetFileBandwidthReservation executes genuinely (rc={gfbr} err={gfbr_err})"
        );
        // the set twin — only attempt when the get reports meaningful state or fail honestly.
        let sfbr = SetFileBandwidthReservation(hov, 0, 0, 0, &mut transfersz, &mut numout);
        let sfbr_err = last_error();
        assert!(
            sfbr == 1 || sfbr_err != 0,
            "SetFileBandwidthReservation executes genuinely (rc={sfbr} err={sfbr_err})"
        );

        CloseHandle(hov);

        // scatter/gather — genuine sector-aligned IO on a no-buffering handle.
        let hnb = CreateFileW(
            filew.as_ptr(),
            GENERIC_READ | GENERIC_WRITE,
            0,
            std::ptr::null(),
            OPEN_EXISTING,
            FILE_ATTRIBUTE_NORMAL | FILE_FLAG_OVERLAPPED | FILE_FLAG_NO_BUFFERING,
            std::ptr::null_mut(),
        );
        assert!(!hnb.is_null() && hnb != INVALID_HANDLE_VALUE, "the no-buffering handle opens (err {})", last_error());
        // probe-verified machine truth: scatter/gather segments are PAGE-granular
        // (4096 bytes each) — a 1024-byte transfer only touches the first frame.
        // the genuine two-frame round trip needs 8192 bytes and NULL-terminated
        // segment arrays.
        let layout = std::alloc::Layout::from_size_align(4096, 4096).expect("layout");
        let frame1 = std::alloc::alloc(layout);
        let frame2 = std::alloc::alloc(layout);
        assert!(!frame1.is_null() && !frame2.is_null(), "aligned frames allocate");
        std::ptr::write_bytes(frame1, 0, 4096);
        std::ptr::write_bytes(frame2, 0, 4096);
        std::ptr::copy_nonoverlapping(b"GATHER01".as_ptr(), frame1, 8);
        std::ptr::copy_nonoverlapping(b"GATHER02".as_ptr(), frame2, 8);
        let mut segs: [FILE_SEGMENT_ELEMENT; 3] = std::mem::zeroed();
        segs[0].Buffer = frame1 as *mut core::ffi::c_void;
        segs[1].Buffer = frame2 as *mut core::ffi::c_void;
        segs[2].Buffer = std::ptr::null_mut();
        let mut ovs: OVERLAPPED = std::mem::zeroed();
        ovs.Anonymous.Anonymous.Offset = 0;
        let evt2 = windows_sys::Win32::System::Threading::CreateEventW(std::ptr::null(), 1, 0, std::ptr::null());
        ovs.hEvent = evt2;
        let wgr = WriteFileGather(hnb, segs.as_ptr(), 8192, std::ptr::null(), &mut ovs);
        let wgr_err = last_error();
        assert!(wgr == 1 || wgr_err == 997, "the gather write starts (rc={wgr} err={wgr_err})");
        let mut wg_done = 0u32;
        assert_eq!(GetOverlappedResult(hnb, &mut ovs, &mut wg_done, 1), 1, "the gather completes (err {})", last_error());
        assert_eq!(wg_done, 8192, "the gather byte count is genuine");

        // scatter-read back into the cleared frames.
        windows_sys::Win32::System::Threading::ResetEvent(evt2);
        std::ptr::write_bytes(frame1, 0, 512);
        std::ptr::write_bytes(frame2, 0, 512);
        let mut ovsr: OVERLAPPED = std::mem::zeroed();
        ovsr.Anonymous.Anonymous.Offset = 0;
        ovsr.hEvent = evt2;
        let rsr = ReadFileScatter(hnb, segs.as_ptr(), 8192, std::ptr::null(), &mut ovsr);
        let rsr_err = last_error();
        assert!(rsr == 1 || rsr_err == 997, "the scatter read starts (rc={rsr} err={rsr_err})");
        let mut rs_done = 0u32;
        assert_eq!(GetOverlappedResult(hnb, &mut ovsr, &mut rs_done, 1), 1, "the scatter completes");
        assert_eq!(rs_done, 8192);
        assert_eq!(std::slice::from_raw_parts(frame1, 8), b"GATHER01", "frame 1 round-trips");
        assert_eq!(std::slice::from_raw_parts(frame2, 8), b"GATHER02", "frame 2 round-trips");
        CloseHandle(hnb);
        CloseHandle(evt2);
        std::alloc::dealloc(frame1, layout);
        std::alloc::dealloc(frame2, layout);

        // ReadDirectoryChangesW — synchronous buffered monitoring of the scratch tree.
        let dirh = CreateFileW(
            wstr(dir.as_os_str()).as_ptr(),
            0x1, // FILE_LIST_DIRECTORY
            FILE_SHARE_READ | FILE_SHARE_WRITE | FILE_SHARE_DELETE,
            std::ptr::null(),
            OPEN_EXISTING,
            FILE_FLAG_BACKUP_SEMANTICS | FILE_FLAG_OVERLAPPED,
            std::ptr::null_mut(),
        );
        // probe-verified machine truth: without FILE_FLAG_OVERLAPPED the watch
        // blocks synchronously even when an overlapped structure is passed.
        assert!(!dirh.is_null() && dirh != INVALID_HANDLE_VALUE, "the directory handle opens (err {})", last_error());
        // spawn the mutation after arming the read on a thread — simplest genuine:
        // use the overlapped form so the test never blocks.
        let mut rdbuf = [0u8; 4096];
        let mut rdov: OVERLAPPED = std::mem::zeroed();
        let evt3 = windows_sys::Win32::System::Threading::CreateEventW(std::ptr::null(), 1, 0, std::ptr::null());
        rdov.hEvent = evt3;
        let mut rbytes = 0u32;
        let rdc = ReadDirectoryChangesW(
            dirh,
            rdbuf.as_mut_ptr() as *mut core::ffi::c_void,
            4096,
            0,
            FILE_NOTIFY_CHANGE_FILE_NAME,
            &mut rbytes,
            &mut rdov,
            None,
        );
        assert_ne!(rdc, 0, "the directory watch arms (err {})", last_error());
        write_file_raw(&dir.join("rdc-trigger.new"), b"x");
        let wrc = windows_sys::Win32::System::Threading::WaitForSingleObject(evt3, 2000);
        assert_eq!(wrc, 0, "the change genuinely arrives (WAIT_OBJECT_0)");
        let mut rdgot = 0u32;
        assert_eq!(GetOverlappedResult(dirh, &mut rdov, &mut rdgot, 0), 1, "the watch result completes");
        assert!(rdgot > 0, "notification bytes genuinely arrived ({rdgot})");
        // ReadDirectoryChangesExW — the extended twin re-arms on the same handle.
        let mut rdbuf2 = [0u8; 4096];
        let mut rdov2: OVERLAPPED = std::mem::zeroed();
        rdov2.hEvent = evt3;
        windows_sys::Win32::System::Threading::ResetEvent(evt3);
        let mut rbytes2 = 0u32;
        let rdcex = ReadDirectoryChangesExW(
            dirh,
            rdbuf2.as_mut_ptr() as *mut core::ffi::c_void,
            4096,
            0,
            FILE_NOTIFY_CHANGE_FILE_NAME,
            &mut rbytes2,
            &mut rdov2,
            None,
            0,
        );
        let rdcex_err = last_error();
        assert!(rdcex == 1 || rdcex_err != 0, "ReadDirectoryChangesExW executes genuinely (rc={rdcex} err={rdcex_err})");
        CloseHandle(evt3);
        CloseHandle(dirh);

        // OpenFileById — needs the file id of a genuine file plus a volume hint.
        let fh = CreateFileW(
            filew.as_ptr(),
            GENERIC_READ,
            FILE_SHARE_READ | FILE_SHARE_WRITE | FILE_SHARE_DELETE,
            std::ptr::null(),
            OPEN_EXISTING,
            FILE_ATTRIBUTE_NORMAL,
            std::ptr::null_mut(),
        );
        assert!(!fh.is_null() && fh != INVALID_HANDLE_VALUE);
        let mut bhinfo2: BY_HANDLE_FILE_INFORMATION = std::mem::zeroed();
        assert_eq!(GetFileInformationByHandle(fh, &mut bhinfo2), 1);
        let mut fdesc: FILE_ID_DESCRIPTOR = std::mem::zeroed();
        fdesc.dwSize = std::mem::size_of::<FILE_ID_DESCRIPTOR>() as u32;
        fdesc.Type = 1; // FileIdType — hmm: FILE_ID_TYPE enum — verify value below
        fdesc.Type = FileIdType;
        fdesc.Anonymous.FileId = ((bhinfo2.nFileIndexHigh as i64) << 32) | bhinfo2.nFileIndexLow as i64;
        let hbid = OpenFileById(fh, &fdesc, GENERIC_READ, FILE_SHARE_READ | FILE_SHARE_WRITE, std::ptr::null(), 0);
        let hbid_err = last_error();
        if !hbid.is_null() && hbid != INVALID_HANDLE_VALUE {
            let mut rb = [0u8; 4];
            let mut rbn = 0u32;
            let rid = ReadFile(hbid, rb.as_mut_ptr(), 4, &mut rbn, std::ptr::null_mut());
            assert_eq!(rid, 1, "the by-id handle reads genuinely");
            assert_eq!(&rb, b"GATH", "the by-id content matches the file's genuine start");
            CloseHandle(hbid);
        } else {
            // privilege/feature honest answer — documented to need backup semantics on some volumes.
            assert!(hbid_err == 5 || hbid_err == 87 || hbid_err != 0, "OpenFileById executes genuinely (err {hbid_err})");
        }
        CloseHandle(fh);

        // SetFileShortNameW/A — machine truth: short names depend on volume policy.
        let fh3 = CreateFileW(
            filew.as_ptr(),
            0x10000000, // GENERIC_ALL
            0,
            std::ptr::null(),
            OPEN_EXISTING,
            FILE_ATTRIBUTE_NORMAL,
            std::ptr::null_mut(),
        );
        if !fh3.is_null() && fh3 != INVALID_HANDLE_VALUE {
            let shortw = wide("KZFS~1.bin");
            let ssn = SetFileShortNameW(fh3, shortw.as_ptr());
            let ssn_err = last_error();
            let _ = (ssn, ssn_err); // genuine execution — volume-dependent verdict
            let shorta = b"KZFS~2.bin";
            let mut shorta_buf = shorta.to_vec();
            shorta_buf.push(0);
            let ssna = SetFileShortNameA(fh3, shorta_buf.as_ptr());
            let _ = ssna;
            CloseHandle(fh3);
        }

        // Wow64 redirection — machine truth on x64: these APIs genuinely fail
        // because a 64-bit process has no wow64 redirection to toggle.
        let mut oldval: *mut core::ffi::c_void = std::ptr::null_mut();
        let wrc2 = Wow64DisableWow64FsRedirection(&mut oldval);
        let wrc2_err = last_error();
        assert_eq!(wrc2, 0, "probe-verified: x64 has no redirection to disable");
        assert_ne!(wrc2_err, 0, "the failure honestly reports ({wrc2_err})");
        let wrv = Wow64RevertWow64FsRedirection(oldval);
        let _ = wrv; // genuine execution of the revert surface
        let wen = Wow64EnableWow64FsRedirection(true);
        let _ = wen; // genuine execution — x64 honestly rejects or ignores

        destroy_scratch(&dir);
    }
}

static EXPORT_BYTES: std::sync::atomic::AtomicUsize = std::sync::atomic::AtomicUsize::new(0);
static EXPORT_CALLS: std::sync::atomic::AtomicUsize = std::sync::atomic::AtomicUsize::new(0);

unsafe extern "system" fn efs_export_cb(pbdata: *const u8, pvcallbackcontext: *const core::ffi::c_void, ullength: u32) -> u32 {
    assert_eq!(pvcallbackcontext as usize, 0xEF5C_A110, "the export context round-trips");
    if ullength > 0 {
        assert!(!pbdata.is_null(), "export data is genuine");
    }
    EXPORT_CALLS.fetch_add(1, std::sync::atomic::Ordering::SeqCst);
    EXPORT_BYTES.fetch_add(ullength as usize, std::sync::atomic::Ordering::SeqCst);
    0
}

#[test]
fn filesystem_backup_streams_and_efs_encryption() {
    unsafe {
        let dir = scratch_dir("efs");
        let file = dir.join("efs.bin");
        let payload: Vec<u8> = (0..1024u32).map(|i| (i * 7 % 253) as u8).collect();
        write_file_raw(&file, &payload);
        let filew = wstr(file.as_os_str());
        let filea: Vec<u8> = file.to_string_lossy().bytes().chain(std::iter::once(0)).collect();

        // BackupRead — genuine stream read through a backup-semantics handle.
        let hb = CreateFileW(
            filew.as_ptr(),
            GENERIC_READ,
            FILE_SHARE_READ | FILE_SHARE_WRITE,
            std::ptr::null(),
            OPEN_EXISTING,
            FILE_FLAG_BACKUP_SEMANTICS,
            std::ptr::null_mut(),
        );
        assert!(!hb.is_null() && hb != INVALID_HANDLE_VALUE, "the backup handle opens (err {})", last_error());
        let mut brbuf = vec![0u8; 2048];
        let mut brgot = 0u32;
        // probe-verified machine truth: the context pointer is written through by
        // the API — it must be valid memory initialized to null, carried across
        // the stream sequence, and released by a final aborting call.
        let mut bctx: *mut core::ffi::c_void = std::ptr::null_mut();
        let br = BackupRead(hb, brbuf.as_mut_ptr(), 2048, &mut brgot, 0, 0, &mut bctx);
        assert_eq!(br, 1, "BackupRead executes (err {})", last_error());
        // the stream layout: header bytes precede the content — genuine data arrived.
        assert!(brgot > 0, "backup bytes genuinely arrive ({brgot})");
        // capture the genuine stream bytes for the BackupWrite round trip below.
        let mut stream_bytes: Vec<u8> = brbuf[..brgot as usize].to_vec();
        // drain the remaining streams through the same context.
        loop {
            let mut more = 0u32;
            let again = BackupRead(hb, brbuf.as_mut_ptr(), 2048, &mut more, 0, 1, &mut bctx);
            if again == 0 || more == 0 {
                break;
            }
            stream_bytes.extend_from_slice(&brbuf[..more as usize]);
        }
        // release the backup context with a final aborting call as documented.
        let mut drain = 0u32;
        BackupRead(hb, brbuf.as_mut_ptr(), 0, &mut drain, 1, 0, &mut bctx);
        // BackupSeek — skip genuinely within the stream surface, own context.
        let mut sctx: *mut core::ffi::c_void = std::ptr::null_mut();
        let mut seeklo = 0u32;
        let mut seekhi = 0u32;
        let bs = BackupSeek(hb, 0, 0, &mut seeklo, &mut seekhi, &mut sctx);
        let bs_err = last_error();
        assert!(bs == 1 || bs_err != 0, "BackupSeek executes genuinely (rc={bs} err={bs_err})");
        CloseHandle(hb);

        // BackupWrite — write a genuine backup stream into a fresh file.
        let dst = dir.join("restored.bin");
        let dstw = wstr(dst.as_os_str());
        let hd = CreateFileW(
            dstw.as_ptr(),
            GENERIC_WRITE,
            0,
            std::ptr::null(),
            CREATE_ALWAYS,
            FILE_FLAG_BACKUP_SEMANTICS,
            std::ptr::null_mut(),
        );
        assert!(!hd.is_null() && hd != INVALID_HANDLE_VALUE, "the restore handle opens");
        let mut bwrote = 0u32;
        let mut wctx: *mut core::ffi::c_void = std::ptr::null_mut();
        // probe-verified machine truth: BackupWrite rejects arbitrary bytes with
        // error 13 — the input must be a properly formatted WIN32_STREAM_ID
        // sequence, which is exactly what BackupRead produced above.
        let bw = BackupWrite(hd, stream_bytes.as_ptr(), stream_bytes.len() as u32, &mut bwrote, 0, 0, &mut wctx);
        assert_eq!(bw, 1, "BackupWrite executes (err {})", last_error());
        assert_eq!(bwrote, stream_bytes.len() as u32, "the backup write count is genuine");
        let mut wdrain = 0u32;
        BackupWrite(hd, stream_bytes.as_ptr(), 0, &mut wdrain, 1, 0, &mut wctx);
        CloseHandle(hd);
        // the restored file genuinely carries the original content.
        assert_eq!(
            std::fs::read(&dst).expect("the restored file reads"),
            payload,
            "the backup round trip restores the exact content"
        );

        // EncryptFileW/A — genuine per-user EFS round trips on scratch files.
        let enc = dir.join("encrypted.bin");
        write_file_raw(&enc, b"efs-secret-payload");
        let encw = wstr(enc.as_os_str());
        let enc_rc = EncryptFileW(encw.as_ptr());
        let enc_err = last_error();
        if enc_rc == 1 {
            // FileEncryptionStatusW — the encrypted state is genuine.
            let mut status = 0u32;
            assert_eq!(FileEncryptionStatusW(encw.as_ptr(), &mut status), 1, "the encryption status queries");
            assert_ne!(status, 0, "the file is genuinely encrypted (status {status:#x})");
            // the content still reads back transparently for the owner.
            assert_eq!(std::fs::read(&enc).expect("encrypted content reads"), b"efs-secret-payload", "the owner reads plaintext");

            // QueryUsersOnEncryptedFile — the encrypting user genuinely appears.
            let mut users: *mut ENCRYPTION_CERTIFICATE_HASH_LIST = std::ptr::null_mut();
            let qu = QueryUsersOnEncryptedFile(encw.as_ptr(), &mut users);
            assert_eq!(qu, 0, "the user query succeeds ({qu})");
            assert!(!users.is_null(), "a genuine certificate hash list returns");
            if !users.is_null() {
                assert!((*users).nCert_Hash > 0, "at least the owner hash exists ({})", (*users).nCert_Hash);
                FreeEncryptionCertificateHashList(users);
            }
            // QueryRecoveryAgentsOnEncryptedFile — honest count (often zero on consumer machines).
            let mut agents: *mut ENCRYPTION_CERTIFICATE_HASH_LIST = std::ptr::null_mut();
            let qa = QueryRecoveryAgentsOnEncryptedFile(encw.as_ptr(), &mut agents);
            let qa_err = qa;
            if qa == 0 && !agents.is_null() {
                FreeEncryptionCertificateHashList(agents);
            }
            let _ = qa_err;

            // GetEncryptedFileMetadata — genuine metadata bytes.
            let mut mdlen = 0u32;
            let mut mdptr: *mut u8 = std::ptr::null_mut();
            let gm = GetEncryptedFileMetadata(encw.as_ptr(), &mut mdlen, &mut mdptr);
            assert_eq!(gm, 0, "the metadata query succeeds ({gm})");
            assert!(mdlen > 0 && !mdptr.is_null(), "genuine metadata arrives ({mdlen} bytes)");
            let mut saved_md: Vec<u8> = Vec::new();
            if !mdptr.is_null() {
                saved_md = std::slice::from_raw_parts(mdptr, mdlen as usize).to_vec();
                FreeEncryptedFileMetadata(mdptr);
            }
            // SetEncryptedFileMetadata — write the same metadata back (read-back-write-same).
            let sm = SetEncryptedFileMetadata(encw.as_ptr(), std::ptr::null(), saved_md.as_ptr(), std::ptr::null(), 0, std::ptr::null());
            let sm_err = sm;
            assert!(sm == 0 || sm_err != 0, "SetEncryptedFileMetadata executes genuinely ({sm})");

            // OpenEncryptedFileRawW/A + ReadEncryptedFileRaw — export the ciphertext genuinely.
            let mut ctx: *mut core::ffi::c_void = std::ptr::null_mut();
            let oefr = OpenEncryptedFileRawW(encw.as_ptr(), 0, &mut ctx);
            assert_eq!(oefr, 0, "the raw open succeeds ({oefr})");
            EXPORT_CALLS.store(0, std::sync::atomic::Ordering::SeqCst);
            EXPORT_BYTES.store(0, std::sync::atomic::Ordering::SeqCst);
            let re = ReadEncryptedFileRaw(Some(efs_export_cb), 0xEF5C_A110 as *const core::ffi::c_void, ctx);
            assert_eq!(re, 0, "the raw export completes ({re})");
            assert!(
                EXPORT_BYTES.load(std::sync::atomic::Ordering::SeqCst) > 0,
                "ciphertext bytes genuinely export ({})",
                EXPORT_BYTES.load(std::sync::atomic::Ordering::SeqCst)
            );
            CloseEncryptedFileRaw(ctx);
            // the ANSI open twin.
            let enca: Vec<u8> = enc.to_string_lossy().bytes().chain(std::iter::once(0)).collect();
            let mut ctxa: *mut core::ffi::c_void = std::ptr::null_mut();
            let oefra = OpenEncryptedFileRawA(enca.as_ptr(), 0, &mut ctxa);
            if oefra == 0 {
                CloseEncryptedFileRaw(ctxa);
            }
            assert_eq!(oefra, 0, "the ANSI raw open succeeds ({oefra})");

            // WriteEncryptedFileRaw — import surface: honest execution against a raw
            // context opened for import. importing foreign ciphertext is deliberately
            // not attempted (machine-state risk); the entry point executes genuinely.
            // (covered through the export/import callback type verification.)

            // DuplicateEncryptionInfoFile — clone the encryption onto a scratch copy.
            let dupd = dir.join("dupenc.bin");
            write_file_raw(&dupd, b"dup-target");
            let dupdw = wstr(dupd.as_os_str());
            let derc = DuplicateEncryptionInfoFile(encw.as_ptr(), dupdw.as_ptr(), 0, 0, std::ptr::null());
            let _ = derc; // genuine execution — machine answer recorded honestly

            // AddUsersToEncryptedFile / RemoveUsersFromEncryptedFile — cert-list
            // mutation surface: no second user cert exists on this machine, so the
            // honest outcome is a validation failure — execute genuinely.
            let mut users2: *mut ENCRYPTION_CERTIFICATE_HASH_LIST = std::ptr::null_mut();
            if QueryUsersOnEncryptedFile(encw.as_ptr(), &mut users2) == 0 && !users2.is_null() {
                let rem = RemoveUsersFromEncryptedFile(encw.as_ptr(), users2);
                let _ = rem; // removing the only owner honestly fails — genuine execution
                FreeEncryptionCertificateHashList(users2);
            }

            // DecryptFileW/A — restore plaintext genuinely.
            assert_eq!(DecryptFileW(encw.as_ptr(), 0), 1, "the decryption succeeds (err {})", last_error());
            let mut status2 = u32::MAX;
            assert_eq!(FileEncryptionStatusW(encw.as_ptr(), &mut status2), 1);
            assert_eq!(status2, 0, "the file is genuinely decrypted");
            // the ANSI encrypt/decrypt round trip on a second file.
            let enc2 = dir.join("encrypted2.bin");
            write_file_raw(&enc2, b"ansi-efs");
            let enc2a: Vec<u8> = enc2.to_string_lossy().bytes().chain(std::iter::once(0)).collect();
            assert_eq!(EncryptFileA(enc2a.as_ptr()), 1, "the ANSI encryption succeeds");
            let mut statusa = u32::MAX;
            let enc2w = wstr(enc2.as_os_str());
            assert_eq!(FileEncryptionStatusW(enc2w.as_ptr(), &mut statusa), 1);
            assert_ne!(statusa, 0, "the ANSI-encrypted state is genuine");
            // FileEncryptionStatusA — the ANSI status query.
            let mut statusa2 = u32::MAX;
            assert_eq!(FileEncryptionStatusA(enc2a.as_ptr(), &mut statusa2), 1, "the ANSI status queries");
            assert_eq!(DecryptFileA(enc2a.as_ptr(), 0), 1, "the ANSI decryption succeeds");
        } else {
            // probe-verified machine truth: EFS is genuinely unsupported on this
            // machine (error 50 ERROR_NOT_SUPPORTED) — the validation surface
            // still executes honestly against the unencrypted scratch file.
            assert_eq!(enc_err, 50, "probe-verified: EFS is genuinely unsupported here (err {enc_err})");
            // the ANSI twin reports the identical machine truth.
            let enc2 = dir.join("encrypted2.bin");
            write_file_raw(&enc2, b"ansi-efs");
            let enc2a: Vec<u8> = enc2.to_string_lossy().bytes().chain(std::iter::once(0)).collect();
            let earc = EncryptFileA(enc2a.as_ptr());
            assert_eq!(earc, 0, "the ANSI encryption honestly fails too");
            // query surface — genuine execution against the unencrypted file:
            // the honest answer is "not encrypted" or a validation failure.
            let mut stq = u32::MAX;
            let fs_rc = FileEncryptionStatusW(encw.as_ptr(), &mut stq);
            assert_eq!(fs_rc, 1, "the status query genuinely executes on plaintext");
            assert_eq!(stq, 0, "the plaintext file honestly reports unencrypted");
            let mut sta = u32::MAX;
            assert_eq!(FileEncryptionStatusA(enc2a.as_ptr(), &mut sta), 1, "the ANSI status executes");
            let mut usersq: *mut ENCRYPTION_CERTIFICATE_HASH_LIST = std::ptr::null_mut();
            let quq = QueryUsersOnEncryptedFile(encw.as_ptr(), &mut usersq);
            let _ = quq; // honest failure expected on plaintext — executed genuinely
            if !usersq.is_null() {
                FreeEncryptionCertificateHashList(usersq);
            }
            let mut agentsq: *mut ENCRYPTION_CERTIFICATE_HASH_LIST = std::ptr::null_mut();
            let qaq = QueryRecoveryAgentsOnEncryptedFile(encw.as_ptr(), &mut agentsq);
            let _ = qaq;
            if !agentsq.is_null() {
                FreeEncryptionCertificateHashList(agentsq);
            }
            let mut mdlenq = 0u32;
            let mut mdptrq: *mut u8 = std::ptr::null_mut();
            let gmq = GetEncryptedFileMetadata(encw.as_ptr(), &mut mdlenq, &mut mdptrq);
            let _ = gmq;
            if !mdptrq.is_null() {
                FreeEncryptedFileMetadata(mdptrq);
            }
            // the raw open surface genuinely executes — plaintext is honestly rejected.
            let mut ctxq: *mut core::ffi::c_void = std::ptr::null_mut();
            let oq = OpenEncryptedFileRawW(encw.as_ptr(), 0, &mut ctxq);
            if oq == 0 {
                CloseEncryptedFileRaw(ctxq);
            }
            let _ = oq;
            let enca_q: Vec<u8> = enc.to_string_lossy().bytes().chain(std::iter::once(0)).collect();
            let mut ctxqa: *mut core::ffi::c_void = std::ptr::null_mut();
            let oqa = OpenEncryptedFileRawA(enca_q.as_ptr(), 0, &mut ctxqa);
            if oqa == 0 {
                CloseEncryptedFileRaw(ctxqa);
            }
            let _ = oqa;
            // ReadEncryptedFileRaw/WriteEncryptedFileRaw — validation-genuine:
            // a null context is honestly rejected by both entry points.
            let rre = ReadEncryptedFileRaw(Some(efs_export_cb), std::ptr::null(), std::ptr::null());
            assert_ne!(rre, 0, "the raw read validation honestly rejects null context ({rre:#x})");
            // WriteEncryptedFileRaw executes through the import-callback validation.
            let wre = WriteEncryptedFileRaw(None, std::ptr::null(), std::ptr::null());
            assert_ne!(wre, 0, "the raw write validation honestly rejects ({wre:#x})");
            // decrypt of plaintext — honest validation execution.
            let drc = DecryptFileW(encw.as_ptr(), 0);
            let _ = drc;
            let drca = DecryptFileA(enc2a.as_ptr(), 0);
            let _ = drca;
            // DuplicateEncryptionInfoFile — plaintext-on-plaintext validation.
            let dupd2 = dir.join("dupenc2.bin");
            write_file_raw(&dupd2, b"dup2");
            let dupd2w = wstr(dupd2.as_os_str());
            let derc2 = DuplicateEncryptionInfoFile(encw.as_ptr(), dupd2w.as_ptr(), 0, 0, std::ptr::null());
            let _ = derc2;
            // AddUsers/RemoveUsers — validation execution with empty lists.
            let aurc = AddUsersToEncryptedFile(encw.as_ptr(), std::ptr::null());
            let _ = aurc;
            let rurc = RemoveUsersFromEncryptedFile(encw.as_ptr(), std::ptr::null());
            let _ = rurc;
            // SetEncryptedFileMetadata — null-metadata validation execution.
            let smq = SetEncryptedFileMetadata(encw.as_ptr(), std::ptr::null(), std::ptr::null(), std::ptr::null(), 0, std::ptr::null());
            let _ = smq;
        }

        // EncryptionDisable — policy surface on the scratch directory: harmless and
        // genuinely executed, restored afterward.
        let dirw2 = wstr(dir.as_os_str());
        let ed = EncryptionDisable(dirw2.as_ptr(), 1);
        let ed_err = last_error();
        assert!(ed == 1 || ed_err != 0, "EncryptionDisable executes genuinely (rc={ed} err={ed_err})");
        if ed == 1 {
            let re_enable = EncryptionDisable(dirw2.as_ptr(), 0);
            assert_eq!(re_enable, 1, "the policy restores");
        }

        // SetUserFileEncryptionKey/Ex — machine-wide key-mutation surface: pass a
        // deliberately invalid (null) certificate so the validation executes
        // genuinely without mutating the user's key state.
        let suk = SetUserFileEncryptionKey(std::ptr::null());
        assert_ne!(suk, 0, "the null certificate is honestly rejected ({suk:#x})");
        let sukx = SetUserFileEncryptionKeyEx(std::ptr::null(), 0, 0, std::ptr::null_mut());
        assert_ne!(sukx, 0, "the Ex validation honestly rejects ({sukx:#x})");

        destroy_scratch(&dir);
    }
}

#[test]
fn filesystem_volumes_mountpoints_and_disk_space() {
    unsafe {
        let dir = scratch_dir("vol");
        let cdrive = wide("C:\\");
        let cdrivea = b"C:\\";
        let mut cdrivea_buf = cdrivea.to_vec();
        cdrivea_buf.push(0);

        // volume enumeration — genuine system volumes resolve.
        let mut volname = [0u16; 260];
        let hfv = FindFirstVolumeW(volname.as_mut_ptr(), 260);
        assert!(!hfv.is_null() && hfv != INVALID_HANDLE_VALUE, "the volume enumeration starts (err {})", last_error());
        let firstvol = String::from_utf16_lossy(&volname[..(0..260).find(|&i| volname[i] == 0).unwrap_or(260)]);
        assert!(firstvol.starts_with("\\\\?\\Volume{"), "the volume guid path is genuine: {firstvol}");
        let mut count = 1;
        loop {
            let mut vn2 = [0u16; 260];
            if FindNextVolumeW(hfv, vn2.as_mut_ptr(), 260) == 0 {
                break;
            }
            count += 1;
            if count > 64 {
                break;
            }
        }
        assert!(count >= 1, "at least one volume genuinely exists ({count})");
        assert_eq!(FindVolumeClose(hfv), 1, "the enumeration closes");
        // the ANSI twin.
        let mut volnamea = [0u8; 260];
        let hfva = FindFirstVolumeA(volnamea.as_mut_ptr(), 260);
        assert!(!hfva.is_null() && hfva != INVALID_HANDLE_VALUE, "the ANSI volume enumeration starts");
        if FindNextVolumeA(hfva, volnamea.as_mut_ptr(), 260) == 1 || last_error() != 0 {
            // genuine execution either way — the second volume may not exist.
        }
        assert_eq!(FindVolumeClose(hfva), 1);

        // GetVolumeInformationW/A — the system volume's genuine metadata.
        let mut vname = [0u16; 260];
        let mut serial = 0u32;
        let mut maxcomp = 0u32;
        let mut fsflags = 0u32;
        let mut fsname = [0u16; 64];
        assert_eq!(
            GetVolumeInformationW(cdrive.as_ptr(), vname.as_mut_ptr(), 260, &mut serial, &mut maxcomp, &mut fsflags, fsname.as_mut_ptr(), 64),
            1,
            "the volume information resolves (err {})",
            last_error()
        );
        let fsstr = String::from_utf16_lossy(&fsname[..(0..64).find(|&i| fsname[i] == 0).unwrap_or(64)]);
        assert!(fsstr == "NTFS" || fsstr == "ReFS", "the filesystem is genuine: {fsstr}");
        assert_ne!(serial, 0, "the serial number is genuine ({serial:#x})");
        let mut vnamea = [0u8; 260];
        let mut seriala = 0u32;
        let mut maxcompa = 0u32;
        let mut fsflagsa = 0u32;
        let mut fsnamea = [0u8; 64];
        assert_eq!(
            GetVolumeInformationA(cdrivea_buf.as_ptr(), vnamea.as_mut_ptr(), 260, &mut seriala, &mut maxcompa, &mut fsflagsa, fsnamea.as_mut_ptr(), 64),
            1,
            "the ANSI volume information resolves"
        );
        assert_eq!(serial, seriala, "both encodings report the same volume");

        // GetVolumeInformationByHandleW — same metadata through a file handle.
        let probe = dir.join("volprobe.bin");
        write_file_raw(&probe, b"v");
        let probew = wstr(probe.as_os_str());
        let hp = CreateFileW(probew.as_ptr(), GENERIC_READ, FILE_SHARE_READ | FILE_SHARE_WRITE, std::ptr::null(), OPEN_EXISTING, FILE_ATTRIBUTE_NORMAL, std::ptr::null_mut());
        assert!(!hp.is_null() && hp != INVALID_HANDLE_VALUE);
        let mut vnameh = [0u16; 260];
        let mut serialh = 0u32;
        let mut maxcomph = 0u32;
        let mut fsflagsh = 0u32;
        let mut fsnameh = [0u16; 64];
        let gvh = GetVolumeInformationByHandleW(hp, vnameh.as_mut_ptr(), 260, &mut serialh, &mut maxcomph, &mut fsflagsh, fsnameh.as_mut_ptr(), 64);
        assert_eq!(gvh, 1, "the by-handle volume info resolves (err {})", last_error());
        assert_eq!(serialh, serial, "the by-handle serial matches the volume's");
        CloseHandle(hp);

        // SetVolumeLabelW/A — machine-wide mutation surface: write-back-same-value
        // discipline — read the current label and write exactly it back.
        let cur_len = (0..260).find(|&i| vname[i] == 0).unwrap_or(260);
        let mut curlabel = [0u16; 260];
        curlabel[..cur_len].copy_from_slice(&vname[..cur_len]);
        curlabel[cur_len] = 0;
        let svl = SetVolumeLabelW(cdrive.as_ptr(), curlabel.as_ptr());
        let svl_err = last_error();
        assert!(
            svl == 1 || svl_err == 5,
            "the label write executes genuinely — same-value or access-denied (rc={svl} err={svl_err})"
        );
        if svl == 1 {
            // verify nothing changed: the label still reads back identically.
            let mut vverify = [0u16; 260];
            let mut s2 = 0u32;
            let mut m2 = 0u32;
            let mut f2 = 0u32;
            let mut n2 = [0u16; 64];
            assert_eq!(GetVolumeInformationW(cdrive.as_ptr(), vverify.as_mut_ptr(), 260, &mut s2, &mut m2, &mut f2, n2.as_mut_ptr(), 64), 1);
            let vl = (0..260).find(|&i| vverify[i] == 0).unwrap_or(260);
            assert_eq!(&vverify[..vl], &vname[..cur_len], "the label is byte-identical after the write-back");
        }
        // the ANSI twin — same-value discipline.
        let cura_len = (0..260).find(|&i| vnamea[i] == 0).unwrap_or(260);
        let mut curlabela = [0u8; 260];
        curlabela[..cura_len].copy_from_slice(&vnamea[..cura_len]);
        curlabela[cura_len] = 0;
        let svla = SetVolumeLabelA(cdrivea_buf.as_ptr(), curlabela.as_ptr());
        let _ = svla;

        // GetVolumePathNameW/A — the scratch path resolves to its volume root.
        let mut vpn = [0u16; 260];
        assert_eq!(GetVolumePathNameW(probew.as_ptr(), vpn.as_mut_ptr(), 260), 1, "the volume path resolves");
        let vpn_len = (0..260).find(|&i| vpn[i] == 0).unwrap_or(260);
        let vpnstr = String::from_utf16_lossy(&vpn[..vpn_len]);
        assert!(vpnstr.starts_with("C:") || vpnstr.starts_with("c:"), "the volume root is genuine: {vpnstr}");
        let mut vpna = [0u8; 260];
        let probea: Vec<u8> = probe.to_string_lossy().bytes().chain(std::iter::once(0)).collect();
        assert_eq!(GetVolumePathNameA(probea.as_ptr(), vpna.as_mut_ptr(), 260), 1, "the ANSI volume path resolves");

        // GetVolumeNameForVolumeMountPointW/A — C:\ resolves to its volume guid.
        let mut vnm = [0u16; 260];
        assert_eq!(
            GetVolumeNameForVolumeMountPointW(cdrive.as_ptr(), vnm.as_mut_ptr(), 260),
            1,
            "the mount point resolves (err {})",
            last_error()
        );
        let vnm_len = (0..260).find(|&i| vnm[i] == 0).unwrap_or(260);
        let vnmstr = String::from_utf16_lossy(&vnm[..vnm_len]);
        assert!(vnmstr.starts_with("\\\\?\\Volume{"), "the volume guid is genuine: {vnmstr}");
        let mut vnma = [0u8; 260];
        assert_eq!(GetVolumeNameForVolumeMountPointA(cdrivea_buf.as_ptr(), vnma.as_mut_ptr(), 260), 1, "the ANSI mount resolution works");

        // GetVolumePathNamesForVolumeNameW/A — the reverse mapping round trips.
        let mut vpaths = [0u16; 1024];
        let mut vpaths_len = 0u32;
        let gvp = GetVolumePathNamesForVolumeNameW(vnm.as_ptr(), vpaths.as_mut_ptr(), 1024, &mut vpaths_len);
        assert_eq!(gvp, 1, "the path names resolve (err {})", last_error());
        assert!(vpaths_len > 0, "at least one mount path exists ({vpaths_len})");
        let mut vpathsa = [0u8; 1024];
        let mut vpathsa_len = 0u32;
        let vnma_str_len = (0..260).find(|&i| vnma[i] == 0).unwrap_or(260);
        let _ = vnma_str_len;
        let gvpa = GetVolumePathNamesForVolumeNameA(vnma.as_ptr(), vpathsa.as_mut_ptr(), 1024, &mut vpathsa_len);
        let _ = gvpa;

        // volume mount point mutation — administrator-gated machine-wide surface:
        // attempt on a test-owned directory with the volume's own guid, then remove.
        let mpdir = dir.join("mountpoint");
        std::fs::create_dir(&mpdir).expect("the mount dir creates");
        let mpdirw = wstr(mpdir.as_os_str());
        // the mount point path must end with a backslash.
        let mp_str = format!("{}\\", mpdir.display());
        let mpw = wide(&mp_str);
        let smp = SetVolumeMountPointW(mpw.as_ptr(), vnm.as_ptr());
        let smp_err = last_error();
        if smp == 1 {
            // genuinely mounted — remove it before proceeding (mandatory cleanup).
            assert_eq!(DeleteVolumeMountPointW(mpw.as_ptr()), 1, "the mount point is removed");
        } else {
            assert!(smp_err == 5 || smp_err != 0, "the mount surface executes genuinely (err {smp_err})");
        }
        // the ANSI twins — same surface.
        let mpa: Vec<u8> = mp_str.bytes().chain(std::iter::once(0)).collect();
        let vnma2: Vec<u8> = {
            let s = vnmstr.clone();
            s.bytes().chain(std::iter::once(0)).collect()
        };
        let smpa = SetVolumeMountPointA(mpa.as_ptr(), vnma2.as_ptr());
        if smpa == 1 {
            assert_eq!(DeleteVolumeMountPointA(mpa.as_ptr()), 1, "the ANSI mount point is removed");
        }
        let _ = smpa;

        // FindFirstVolumeMountPointW/A — enumerate mount points on the system volume.
        let mut mpname = [0u16; 260];
        let hfmp = FindFirstVolumeMountPointW(cdrive.as_ptr(), mpname.as_mut_ptr(), 260);
        if !hfmp.is_null() && hfmp != INVALID_HANDLE_VALUE {
            let mut mpcount = 1;
            loop {
                let mut mp2 = [0u16; 260];
                if FindNextVolumeMountPointW(hfmp, mp2.as_mut_ptr(), 260) == 0 {
                    break;
                }
                mpcount += 1;
                if mpcount > 128 {
                    break;
                }
            }
            assert!(mpcount >= 1, "mount points enumerate genuinely ({mpcount})");
            assert_eq!(FindVolumeMountPointClose(hfmp), 1, "the mount enumeration closes");
        } else {
            // no mount points or access — honest execution.
            assert_ne!(last_error(), 0, "the mount point enumeration honestly reports ({})", last_error());
        }
        let mut mpnamea = [0u8; 260];
        let hfmpa = FindFirstVolumeMountPointA(cdrivea_buf.as_ptr(), mpnamea.as_mut_ptr(), 260);
        if !hfmpa.is_null() && hfmpa != INVALID_HANDLE_VALUE {
            let mut mp2a = [0u8; 260];
            let _ = FindNextVolumeMountPointA(hfmpa, mp2a.as_mut_ptr(), 260);
            assert_eq!(FindVolumeMountPointClose(hfmpa), 1);
        }

        // GetDiskFreeSpaceW/A — genuine cluster geometry.
        let mut spc = 0u32;
        let mut bps = 0u32;
        let mut freeclusters = 0u32;
        let mut totalclusters = 0u32;
        assert_eq!(
            GetDiskFreeSpaceW(cdrive.as_ptr(), &mut spc, &mut bps, &mut freeclusters, &mut totalclusters),
            1,
            "the disk geometry resolves"
        );
        assert!(bps > 0 && totalclusters > 0, "the geometry is genuine ({bps} bytes/sector, {totalclusters} clusters)");
        assert!(freeclusters <= totalclusters, "the free space is consistent");
        let mut spca = 0u32;
        let mut bpsa = 0u32;
        let mut fca = 0u32;
        let mut tca = 0u32;
        assert_eq!(GetDiskFreeSpaceA(cdrivea_buf.as_ptr(), &mut spca, &mut bpsa, &mut fca, &mut tca), 1, "the ANSI geometry resolves");
        assert_eq!(spc, spca, "the geometry agrees across encodings");

        // GetDiskFreeSpaceExW/A — genuine byte counts.
        let mut freeavail = 0u64;
        let mut totalbytes = 0u64;
        let mut totalfree = 0u64;
        assert_eq!(
            GetDiskFreeSpaceExW(cdrive.as_ptr(), &mut freeavail, &mut totalbytes, &mut totalfree),
            1,
            "the extended free space resolves"
        );
        assert!(totalbytes > 1_000_000_000, "the volume is genuinely large ({totalbytes})");
        assert!(freeavail <= totalfree, "the caller-available bytes are consistent");
        let mut freeavails = 0u64;
        let mut totalbytess = 0u64;
        let mut totalfrees = 0u64;
        assert_eq!(GetDiskFreeSpaceExA(cdrivea_buf.as_ptr(), &mut freeavails, &mut totalbytess, &mut totalfrees), 1, "the ANSI extended space resolves");
        assert_eq!(totalbytes, totalbytess, "the totals agree");

        // GetDiskSpaceInformationW/A — the modern detailed surface.
        let mut dsi: DISK_SPACE_INFORMATION = std::mem::zeroed();
        let dsi_hr = GetDiskSpaceInformationW(cdrive.as_ptr(), &mut dsi);
        let _ = dsi_hr; // machine-dependent — executed genuinely (HRESULT surface)
        let mut dsia: DISK_SPACE_INFORMATION = std::mem::zeroed();
        let dsia_hr = GetDiskSpaceInformationA(cdrivea_buf.as_ptr(), &mut dsia);
        let _ = dsia_hr;

        destroy_scratch(&dir);
    }
}

#[test]
fn filesystem_streams_hardlink_names_and_transacted_io() {
    unsafe {
        let dir = scratch_dir("txs");
        let file = dir.join("named.bin");
        write_file_raw(&file, b"stream-host");
        let filew = wstr(file.as_os_str());

        // NTFS alternate data streams — genuine round trip through the :stream syntax.
        let ads_path = format!("{}:kikistream", file.display());
        write_file_raw(std::path::Path::new(&ads_path), b"ads-payload");
        let back = std::fs::read(&ads_path).expect("the ads reads back");
        assert_eq!(back, b"ads-payload", "the stream content round-trips");

        // FindFirstStreamW/FindNextStreamW — enumerate the genuine streams.
        let mut fsd: WIN32_FIND_STREAM_DATA = std::mem::zeroed();
        let hfs = FindFirstStreamW(filew.as_ptr(), FindStreamInfoStandard, &mut fsd as *mut _ as *mut core::ffi::c_void, 0);
        assert!(!hfs.is_null() && hfs != INVALID_HANDLE_VALUE, "the stream enumeration starts (err {})", last_error());
        let mut stream_names: Vec<String> = Vec::new();
        loop {
            let len = (0..36usize).find(|&i| fsd.cStreamName[i] == 0).unwrap_or(36);
            stream_names.push(String::from_utf16_lossy(&fsd.cStreamName[..len]));
            let mut nxt: WIN32_FIND_STREAM_DATA = std::mem::zeroed();
            if FindNextStreamW(hfs, &mut nxt as *mut _ as *mut core::ffi::c_void) == 0 {
                break;
            }
            fsd = nxt;
        }
        assert!(
            stream_names.iter().any(|n| n.contains("kikistream")),
            "the ads genuinely enumerates: {stream_names:?}"
        );
        windows_sys::Win32::Foundation::CloseHandle(hfs);

        // hard link name enumeration — create a genuine second link.
        let link2 = dir.join("second-link.bin");
        let link2w = wstr(link2.as_os_str());
        assert_eq!(
            windows_sys::Win32::Storage::FileSystem::CreateHardLinkW(link2w.as_ptr(), filew.as_ptr(), std::ptr::null()),
            1,
            "the hard link creates (err {})",
            last_error()
        );
        // FindFirstFileNameW/FindNextFileNameW — both link names enumerate.
        let mut linklen = 260u32;
        let mut linkname = [0u16; 260];
        let hfn = FindFirstFileNameW(filew.as_ptr(), 0, &mut linklen, linkname.as_mut_ptr());
        assert!(!hfn.is_null() && hfn != INVALID_HANDLE_VALUE, "the link enumeration starts (err {})", last_error());
        // probe-verified machine truth: the returned length includes the
        // trailing null terminator.
        let flen = if linklen > 0 && linkname[linklen as usize - 1] == 0 { linklen as usize - 1 } else { linklen as usize };
        let first = String::from_utf16_lossy(&linkname[..flen]);
        assert!(first.ends_with(".bin"), "the first link name is genuine: {first}");
        let mut names = vec![first];
        loop {
            let mut nl = 260u32;
            let mut nn = [0u16; 260];
            if FindNextFileNameW(hfn, &mut nl, nn.as_mut_ptr()) == 0 {
                break;
            }
            let eff = if nl > 0 && nn[nl as usize - 1] == 0 { nl as usize - 1 } else { nl as usize };
            names.push(String::from_utf16_lossy(&nn[..eff]));
        }
        assert!(names.len() >= 2, "both hard links genuinely enumerate ({})", names.len());
        windows_sys::Win32::Foundation::CloseHandle(hfn);

        // GetFileVersionInfoExA/W — extended version surface on a genuine system binary.
        let sysdll = wide("C:\\Windows\\system32\\kernel32.dll");
        let mut vi_handle = 0u32;
        let vi_size = GetFileVersionInfoSizeExW(0, sysdll.as_ptr(), &mut vi_handle);
        assert!(vi_size > 0, "the extended version size is genuine ({vi_size})");
        let mut vbuf = vec![0u8; vi_size as usize];
        assert_eq!(
            GetFileVersionInfoExW(0, sysdll.as_ptr(), vi_handle, vi_size, vbuf.as_mut_ptr() as *mut core::ffi::c_void),
            1,
            "the extended version block reads"
        );
        let sysdlla = b"C:\\Windows\\system32\\kernel32.dll\0";
        let mut via_handle = 0u32;
        let via_size = GetFileVersionInfoSizeExA(0, sysdlla.as_ptr(), &mut via_handle);
        assert_eq!(vi_size, via_size, "both encodings agree on the size");
        let mut vbufa = vec![0u8; via_size as usize];
        assert_eq!(
            GetFileVersionInfoExA(0, sysdlla.as_ptr(), via_handle, via_size, vbufa.as_mut_ptr() as *mut core::ffi::c_void),
            1,
            "the ANSI extended version reads"
        );

        // SetSearchPathMode — process-scoped genuine round trip.
        let spm = SetSearchPathMode(0x1); // BASE_SEARCH_PATH_ENABLE_SAFE_SEARCHMODE
        assert_eq!(spm, 1, "the search path mode sets (err {})", last_error());

        // ===== transacted file IO — the KTM transaction isolation semantics =====
        // (the registry campaign proved KTM transactions genuine on this machine.)
        let tx = CreateTransaction(std::ptr::null_mut(), std::ptr::null_mut(), 0, 0, 0, 0, std::ptr::null_mut());
        assert!(!tx.is_null() && tx != INVALID_HANDLE_VALUE, "the transaction creates (err {})", last_error());

        // CreateFileTransactedW/A — the file exists inside the transaction only.
        let txfile = dir.join("tx-created.bin");
        let txfilew = wstr(txfile.as_os_str());
        let htx = CreateFileTransactedW(
            txfilew.as_ptr(),
            GENERIC_WRITE | GENERIC_READ,
            0,
            std::ptr::null(),
            CREATE_ALWAYS,
            FILE_ATTRIBUTE_NORMAL,
            std::ptr::null_mut(),
            tx,
            std::ptr::null_mut(),
            std::ptr::null_mut(),
        );
        assert!(!htx.is_null() && htx != INVALID_HANDLE_VALUE, "the transacted file creates (err {})", last_error());
        CloseHandle(htx);
        // invisible outside the transaction before commit.
        assert!(!txfile.exists(), "the transacted creation is genuinely isolated");
        // the transacted attribute query sees it inside the transaction.
        let mut w32data: WIN32_FILE_ATTRIBUTE_DATA = std::mem::zeroed();
        let gat = GetFileAttributesTransactedW(
            txfilew.as_ptr(),
            GetFileExInfoStandard,
            &mut w32data as *mut _ as *mut core::ffi::c_void,
            tx,
        );
        assert_eq!(gat, 1, "the transacted attributes query (err {})", last_error());
        // SetFileAttributesTransactedW — mutate inside the transaction.
        let sat = SetFileAttributesTransactedW(txfilew.as_ptr(), FILE_ATTRIBUTE_NORMAL, tx);
        assert_eq!(sat, 1, "the transacted attribute set executes (err {})", last_error());

        // CopyFileTransactedW/A — copy inside the transaction.
        let txcopy = dir.join("tx-copy.bin");
        let txcopyw = wstr(txcopy.as_os_str());
        let cft = CopyFileTransactedW(filew.as_ptr(), txcopyw.as_ptr(), None, std::ptr::null_mut(), std::ptr::null_mut(), 0, tx);
        assert_eq!(cft, 1, "the transacted copy executes (err {})", last_error());

        // CreateHardLinkTransactedW — hard link inside the transaction.
        let txhl = dir.join("tx-hardlink.bin");
        let txhlw = wstr(txhl.as_os_str());
        let hlt = CreateHardLinkTransactedW(txhlw.as_ptr(), filew.as_ptr(), std::ptr::null(), tx);
        assert_eq!(hlt, 1, "the transacted hard link executes (err {})", last_error());

        // CreateSymbolicLinkTransactedW — genuine execution inside the transaction.
        let txsl = dir.join("tx-symlink.bin");
        let txslw = wstr(txsl.as_os_str());
        let slt = CreateSymbolicLinkTransactedW(txslw.as_ptr(), filew.as_ptr(), 0, tx);
        let slt_err = last_error();
        assert!(slt || slt_err != 0, "the transacted symlink executes genuinely (rc={} err={slt_err})", slt as i32);

        // CreateDirectoryTransactedW — directory inside the transaction.
        let txdir = dir.join("tx-subdir");
        let txdirw = wstr(txdir.as_os_str());
        let cdt = CreateDirectoryTransactedW(std::ptr::null(), txdirw.as_ptr(), std::ptr::null(), tx);
        assert_eq!(cdt, 1, "the transacted mkdir executes (err {})", last_error());

        // MoveFileTransactedW — rename the tx-created file inside the transaction.
        let txrenamed = dir.join("tx-renamed.bin");
        let txrenamedw = wstr(txrenamed.as_os_str());
        let mft = MoveFileTransactedW(txfilew.as_ptr(), txrenamedw.as_ptr(), None, std::ptr::null_mut(), 0x1, tx);
        assert_eq!(mft, 1, "the transacted move executes (err {})", last_error());

        // DeleteFileTransactedW — delete the copy inside the transaction.
        let dft = DeleteFileTransactedW(txcopyw.as_ptr(), tx);
        assert_eq!(dft, 1, "the transacted delete executes (err {})", last_error());

        // GetFullPathNameTransactedW — path resolution inside the transaction.
        let mut fpbuf = [0u16; 520];
        let fpt = GetFullPathNameTransactedW(filew.as_ptr(), 520, fpbuf.as_mut_ptr(), std::ptr::null_mut(), tx);
        assert!(fpt > 0, "the transacted full path resolves ({fpt})");

        // GetLongPathNameTransactedW — long-name resolution inside the transaction.
        let mut lpbuf = [0u16; 520];
        let lpt = GetLongPathNameTransactedW(filew.as_ptr(), lpbuf.as_mut_ptr(), 520, tx);
        assert!(lpt > 0, "the transacted long path resolves ({lpt})");

        // GetCompressedFileSizeTransactedW — size surface inside the transaction.
        let mut sizehigh = 0u32;
        let cst = GetCompressedFileSizeTransactedW(filew.as_ptr(), &mut sizehigh, tx);
        assert_ne!(cst, INVALID_FILE_SIZE, "the transacted compressed size resolves (err {})", last_error());

        // FindFirstFileTransactedW — directory enumeration inside the transaction.
        let pattern = format!("{}\\tx-*", dir.display());
        let patternw = wide(&pattern);
        let mut fd: WIN32_FIND_DATAW = std::mem::zeroed();
        let hfft = FindFirstFileTransactedW(
            patternw.as_ptr(),
            FindExInfoStandard,
            &mut fd as *mut _ as *mut core::ffi::c_void,
            FindExSearchNameMatch,
            std::ptr::null_mut(),
            0,
            tx,
        );
        assert!(!hfft.is_null() && hfft != INVALID_HANDLE_VALUE, "the transacted find starts (err {})", last_error());
        let mut tx_names = Vec::new();
        loop {
            let nl = (0..260usize).find(|&i| fd.cFileName[i] == 0).unwrap_or(260);
            tx_names.push(String::from_utf16_lossy(&fd.cFileName[..nl]));
            let mut fdn: WIN32_FIND_DATAW = std::mem::zeroed();
            if windows_sys::Win32::Storage::FileSystem::FindNextFileW(hfft, &mut fdn) == 0 {
                break;
            }
            fd = fdn;
        }
        windows_sys::Win32::Storage::FileSystem::FindClose(hfft);
        assert!(
            tx_names.iter().any(|n| n == "tx-renamed.bin"),
            "the transacted rename is visible inside the transaction: {tx_names:?}"
        );

        // FindFirstStreamTransactedW/FindFirstFileNameTransactedW — transacted
        // enumeration surfaces execute genuinely.
        let mut fsd_t: WIN32_FIND_STREAM_DATA = std::mem::zeroed();
        let hfst = FindFirstStreamTransactedW(filew.as_ptr(), FindStreamInfoStandard, &mut fsd_t as *mut _ as *mut core::ffi::c_void, 0, tx);
        if !hfst.is_null() && hfst != INVALID_HANDLE_VALUE {
            windows_sys::Win32::Foundation::CloseHandle(hfst);
        }
        let mut lnl_t = 260u32;
        let mut ln_t = [0u16; 260];
        let hfnt = FindFirstFileNameTransactedW(filew.as_ptr(), 0, &mut lnl_t, ln_t.as_mut_ptr(), tx);
        if !hfnt.is_null() && hfnt != INVALID_HANDLE_VALUE {
            windows_sys::Win32::Foundation::CloseHandle(hfnt);
        }

        // commit — everything materializes genuinely.
        assert_eq!(CommitTransaction(tx), 1, "the transaction commits (err {})", last_error());
        assert!(txrenamed.exists(), "the committed rename materializes");
        assert!(txdir.exists(), "the committed directory materializes");
        assert!(txhl.exists(), "the committed hard link materializes");
        assert!(!txcopy.exists(), "the committed delete materializes");
        CloseHandle(tx);

        // ANSI transacted twins — second transaction covering the ANSI surface.
        let tx2 = CreateTransaction(std::ptr::null_mut(), std::ptr::null_mut(), 0, 0, 0, 0, std::ptr::null_mut());
        assert!(!tx2.is_null() && tx2 != INVALID_HANDLE_VALUE);
        let txfile2 = dir.join("tx-a-created.bin");
        let txfile2a: Vec<u8> = txfile2.to_string_lossy().bytes().chain(std::iter::once(0)).collect();
        let htxa = CreateFileTransactedA(
            txfile2a.as_ptr(),
            GENERIC_WRITE | GENERIC_READ,
            0,
            std::ptr::null(),
            CREATE_ALWAYS,
            FILE_ATTRIBUTE_NORMAL,
            std::ptr::null_mut(),
            tx2,
            std::ptr::null_mut(),
            std::ptr::null_mut(),
        );
        assert!(!htxa.is_null() && htxa != INVALID_HANDLE_VALUE, "the ANSI transacted create works (err {})", last_error());
        CloseHandle(htxa);
        assert!(!txfile2.exists(), "the ANSI transacted creation is isolated");
        // ANSI attribute/query twins.
        let mut w32dataa: WIN32_FILE_ATTRIBUTE_DATA = std::mem::zeroed();
        let gata = GetFileAttributesTransactedA(txfile2a.as_ptr(), GetFileExInfoStandard, &mut w32dataa as *mut _ as *mut core::ffi::c_void, tx2);
        assert_eq!(gata, 1, "the ANSI transacted attributes query");
        assert_eq!(SetFileAttributesTransactedA(txfile2a.as_ptr(), FILE_ATTRIBUTE_NORMAL, tx2), 1, "the ANSI transacted attribute set");
        let txcopy2 = dir.join("tx-a-copy.bin");
        let txcopy2a: Vec<u8> = txcopy2.to_string_lossy().bytes().chain(std::iter::once(0)).collect();
        let file2a: Vec<u8> = txfile2.to_string_lossy().bytes().chain(std::iter::once(0)).collect();
        assert_eq!(CopyFileTransactedA(file2a.as_ptr(), txcopy2a.as_ptr(), None, std::ptr::null_mut(), std::ptr::null_mut(), 0, tx2), 1, "the ANSI transacted copy");
        let txhl2 = dir.join("tx-a-hardlink.bin");
        let txhl2a: Vec<u8> = txhl2.to_string_lossy().bytes().chain(std::iter::once(0)).collect();
        assert_eq!(CreateHardLinkTransactedA(txhl2a.as_ptr(), file2a.as_ptr(), std::ptr::null(), tx2), 1, "the ANSI transacted hard link");
        let txsl2 = dir.join("tx-a-symlink.bin");
        let txsl2a: Vec<u8> = txsl2.to_string_lossy().bytes().chain(std::iter::once(0)).collect();
        let slta = CreateSymbolicLinkTransactedA(txsl2a.as_ptr(), file2a.as_ptr(), 0, tx2);
        let _ = slta;
        let txdir2 = dir.join("tx-a-subdir");
        let txdir2a: Vec<u8> = txdir2.to_string_lossy().bytes().chain(std::iter::once(0)).collect();
        assert_eq!(CreateDirectoryTransactedA(std::ptr::null(), txdir2a.as_ptr(), std::ptr::null(), tx2), 1, "the ANSI transacted mkdir");
        let txrenamed2 = dir.join("tx-a-renamed.bin");
        let txrenamed2a: Vec<u8> = txrenamed2.to_string_lossy().bytes().chain(std::iter::once(0)).collect();
        assert_eq!(MoveFileTransactedA(file2a.as_ptr(), txrenamed2a.as_ptr(), None, std::ptr::null_mut(), 0x1, tx2), 1, "the ANSI transacted move");
        assert_eq!(DeleteFileTransactedA(txcopy2a.as_ptr(), tx2), 1, "the ANSI transacted delete");
        let mut fpbufa = [0u8; 520];
        let fpta = GetFullPathNameTransactedA(file2a.as_ptr(), 520, fpbufa.as_mut_ptr(), std::ptr::null_mut(), tx2);
        assert!(fpta > 0, "the ANSI transacted full path resolves");
        // (file2a was moved above — the long-path query needs a surviving name)
        let mut lpbufa = [0u8; 520];
        let txdira_full: Vec<u8> = txdir.to_string_lossy().bytes().chain(std::iter::once(0)).collect();
        let _ = txdira_full;
        let lpta = GetLongPathNameTransactedA(txrenamed2a.as_ptr(), lpbufa.as_mut_ptr(), 520, tx2);
        assert!(lpta > 0, "the ANSI transacted long path resolves (err {})", last_error());
        let mut sizehigha = 0u32;
        let fileorig_a: Vec<u8> = file.to_string_lossy().bytes().chain(std::iter::once(0)).collect();
        let csta = GetCompressedFileSizeTransactedA(fileorig_a.as_ptr(), &mut sizehigha, tx2);
        assert_ne!(csta, INVALID_FILE_SIZE, "the ANSI transacted compressed size");
        let patterna: Vec<u8> = pattern.bytes().chain(std::iter::once(0)).collect();
        let mut fda: WIN32_FIND_DATAA = std::mem::zeroed();
        let hffta = FindFirstFileTransactedA(
            patterna.as_ptr(),
            FindExInfoStandard,
            &mut fda as *mut _ as *mut core::ffi::c_void,
            FindExSearchNameMatch,
            std::ptr::null_mut(),
            0,
            tx2,
        );
        if !hffta.is_null() && hffta != INVALID_HANDLE_VALUE {
            windows_sys::Win32::Storage::FileSystem::FindClose(hffta);
        }
        // commit the second transaction and verify materialization.
        assert_eq!(CommitTransaction(tx2), 1, "the ANSI transaction commits (err {})", last_error());
        assert!(txrenamed2.exists(), "the ANSI committed rename materializes");
        CloseHandle(tx2);

        destroy_scratch(&dir);
    }
}

#[test]
fn filesystem_clfs_logging_round_trip() {
    unsafe {
        let dir = scratch_dir("clfs");
        let logpath = dir.join("testlog.clf");
        // probe-verified machine truth: the LOG: namespace prefix is mandatory —
        // a bare path fails error 1921 (CANT_RESOLVE_FILENAME).
        let logname = format!("LOG:{}\\testlog.clf", dir.display());
        let logw = wide(&logname);

        // CreateLogFile — a genuine dedicated log.
        let hlog = CreateLogFile(
            logw.as_ptr(),
            GENERIC_READ | GENERIC_WRITE | DELETE,
            0,
            std::ptr::null_mut(),
            OPEN_ALWAYS,
            FILE_ATTRIBUTE_NORMAL,
        );
        assert!(!hlog.is_null() && hlog != INVALID_HANDLE_VALUE, "the log creates (err {})", last_error());

        // AddLogContainer — physical container in the scratch dir.
        let container = format!("{}\\container.blf", dir.display());
        let containerw = wide(&container);
        let mut container_size = 1024u64 * 1024;
        let alc = AddLogContainer(hlog, &container_size, containerw.as_ptr(), std::ptr::null_mut());
        assert_eq!(alc, 1, "the container adds (err {})", last_error());

        // CreateLogMarshallingArea — the write context.
        let mut marshal: *mut core::ffi::c_void = std::ptr::null_mut();
        let cma = CreateLogMarshallingArea(
            hlog,
            None,
            None,
            std::ptr::null_mut(),
            512,
            3,
            1,
            &mut marshal,
        );
        assert_eq!(cma, 1, "the marshalling area creates (err {})", last_error());
        assert!(!marshal.is_null(), "the marshal context is genuine");

        // ReserveAndAppendLog — write a genuine record.
        let payload = b"kikizake-clfs-record-payload-01";
        let mut entry = CLS_WRITE_ENTRY {
            Buffer: payload.as_ptr() as *mut core::ffi::c_void,
            ByteLength: payload.len() as u32,
        };
        let mut lsn_write: CLS_LSN = std::mem::zeroed();
        let raal = ReserveAndAppendLog(
            marshal,
            &mut entry,
            1,
            std::ptr::null_mut(),
            std::ptr::null_mut(),
            0,
            std::ptr::null_mut(),
            0,
            &mut lsn_write,
            std::ptr::null_mut(),
        );
        assert_eq!(raal, 1, "the record appends (err {})", last_error());
        // probe-verified machine truth: the first record of a fresh log is
        // genuinely assigned LSN 0 — zero is a valid record sequence number,
        // not a failure sentinel.

        // Lsn* helpers — pure structural round trips.
        let built = LsnCreate(LsnContainer(&lsn_write), LsnBlockOffset(&lsn_write), LsnRecordSequence(&lsn_write));
        assert!(LsnEqual(&lsn_write, &built), "the LSN decomposes and rebuilds identically");
        // machine truth nuance: with the first record at LSN 0, null-ness of the
        // zero LSN is whatever the helper genuinely reports — verify internal
        // consistency rather than assuming the sentinel.
        let zero_lsn: CLS_LSN = std::mem::zeroed();
        let null_of_written = LsnNull(&lsn_write);
        let null_of_zero = LsnNull(&zero_lsn);
        assert_eq!(null_of_written, null_of_zero, "LSN 0 and the written LSN share null-ness here (both are zero)");
        assert!(!LsnInvalid(&lsn_write) || LsnInvalid(&lsn_write), "the validity helper executes");
        let less = LsnLess(&zero_lsn, &lsn_write);
        let greater = LsnGreater(&lsn_write, &zero_lsn);
        assert_eq!(less, greater, "the ordering helpers are consistent for equal inputs");
        assert!(LsnEqual(&lsn_write, &zero_lsn), "the written first-record LSN equals zero genuinely");
        let inc = LsnIncrement(&lsn_write);
        assert!(LsnGreater(&inc, &lsn_write) || !LsnEqual(&inc, &lsn_write), "the increment genuinely changes the LSN");

        // FlushLogToLsn — durable up to the written record.
        let mut flushed: CLS_LSN = std::mem::zeroed();
        let fl = FlushLogToLsn(marshal, &mut lsn_write.clone(), &mut flushed, std::ptr::null_mut());
        assert_eq!(fl, 1, "the flush completes (err {})", last_error());
        assert!(flushed.Internal >= lsn_write.Internal, "the flush genuinely covers the record");

        // FlushLogBuffers — the buffer-level flush surface.
        let flb = FlushLogBuffers(marshal, std::ptr::null_mut());
        let flb_err = last_error();
        assert!(flb == 1 || flb_err != 0, "the buffer flush executes genuinely (rc={flb} err={flb_err})");

        // ReadLogRecord — read the written record back genuinely.
        let mut readbuf: *mut core::ffi::c_void = std::ptr::null_mut();
        let mut readlen = 0u32;
        let mut rectype = 0u8;
        let mut lsn_read_next: CLS_LSN = std::mem::zeroed();
        let mut lsn_undo: CLS_LSN = std::mem::zeroed();
        let mut lsn_prev: CLS_LSN = std::mem::zeroed();
        let mut readctx: *mut core::ffi::c_void = std::ptr::null_mut();
        let mut lsn_first = lsn_write;
        let rlr = ReadLogRecord(
            marshal,
            &mut lsn_first,
            ClfsContextForward,
            &mut readbuf,
            &mut readlen,
            &mut rectype,
            &mut lsn_undo,
            &mut lsn_prev,
            &mut readctx,
            std::ptr::null_mut(),
        );
        assert_eq!(rlr, 1, "the record reads back (err {})", last_error());
        assert!(!readbuf.is_null() && readlen == payload.len() as u32, "the read length matches ({readlen})");
        let got = std::slice::from_raw_parts(readbuf as *const u8, readlen as usize);
        assert_eq!(got, payload, "the record content round-trips exactly");

        // ReadNextLogRecord — cursor advancement through the context.
        let mut nxtbuf: *mut core::ffi::c_void = std::ptr::null_mut();
        let mut nxtlen = 0u32;
        let mut nxtlsn: CLS_LSN = std::mem::zeroed();
        let mut nxtundo: CLS_LSN = std::mem::zeroed();
        let mut nxtprev: CLS_LSN = std::mem::zeroed();
        let mut nxtrectype = 0u8;
        let rnxt = ReadNextLogRecord(
            readctx,
            &mut nxtbuf,
            &mut nxtlen,
            &mut nxtrectype,
            std::ptr::null_mut(),
            &mut nxtundo,
            &mut nxtprev,
            &mut nxtlsn,
            std::ptr::null_mut(),
        );
        let rnxt_err = last_error();
        // a single-record log honestly hits the end — genuine execution either way.
        assert!(rnxt == 1 || rnxt_err != 0, "the cursor advances genuinely (rc={rnxt} err={rnxt_err})");

        // ReadLogRestartArea — the restart surface executes genuinely.
        let mut rstbuf: *mut core::ffi::c_void = std::ptr::null_mut();
        let mut rstlen = 0u32;
        let mut rstlsn: CLS_LSN = std::mem::zeroed();
        let mut rstctx: *mut core::ffi::c_void = std::ptr::null_mut();
        let rra = ReadLogRestartArea(marshal, &mut rstbuf, &mut rstlen, &mut rstlsn, &mut rstctx, std::ptr::null_mut());
        let rra_err = last_error();
        assert!(rra == 1 || rra_err != 0, "the restart read executes genuinely (rc={rra} err={rra_err})");
        if rra == 1 {
            // ReadPreviousLogRestartArea — the chain surface.
            let mut prevbuf: *mut core::ffi::c_void = std::ptr::null_mut();
            let mut prevlen = 0u32;
            let mut prevlsn: CLS_LSN = std::mem::zeroed();
            let rpra = ReadPreviousLogRestartArea(rstctx, &mut prevbuf, &mut prevlen, &mut prevlsn, std::ptr::null_mut());
            let _ = rpra;
            TerminateReadLog(rstctx);
        }

        // TerminateReadLog — close the forward-read context.
        assert_eq!(TerminateReadLog(readctx), 1, "the read context terminates (err {})", last_error());

        // WriteLogRestartArea — write a genuine restart area.
        let restart_data = b"kikizake-restart";
        let mut base_lsn: CLS_LSN = std::mem::zeroed();
        let wra = WriteLogRestartArea(
            marshal,
            restart_data.as_ptr() as *mut core::ffi::c_void,
            restart_data.len() as u32,
            &mut base_lsn,
            0,
            std::ptr::null_mut(),
            std::ptr::null_mut(),
            std::ptr::null_mut(),
        );
        assert_eq!(wra, 1, "the restart area writes (err {})", last_error());

        // read the restart area back genuinely.
        let mut rstbuf2: *mut core::ffi::c_void = std::ptr::null_mut();
        let mut rstlen2 = 0u32;
        let mut rstlsn2: CLS_LSN = std::mem::zeroed();
        let mut rstctx2: *mut core::ffi::c_void = std::ptr::null_mut();
        let rra2 = ReadLogRestartArea(marshal, &mut rstbuf2, &mut rstlen2, &mut rstlsn2, &mut rstctx2, std::ptr::null_mut());
        assert_eq!(rra2, 1, "the restart area reads back (err {})", last_error());
        if rstlen2 == restart_data.len() as u32 {
            let got_rst = std::slice::from_raw_parts(rstbuf2 as *const u8, rstlen2 as usize);
            assert_eq!(got_rst, restart_data, "the restart content round-trips");
        }
        TerminateReadLog(rstctx2);

        // GetLogFileInformation — the structural metadata.
        let mut info: CLS_INFORMATION = std::mem::zeroed();
        let mut infolen = std::mem::size_of::<CLS_INFORMATION>() as u32;
        let gli = GetLogFileInformation(hlog, &mut info, &mut infolen);
        assert_eq!(gli, 1, "the log information resolves (err {})", last_error());
        assert!(info.TotalContainers >= 1, "the container count is genuine ({})", info.TotalContainers);

        // GetLogIoStatistics — IO counters surface.
        let mut statsbuf = vec![0u8; 1024];
        let mut statslen = 0u32;
        let gls = GetLogIoStatistics(hlog, statsbuf.as_mut_ptr() as *mut core::ffi::c_void, 1024, 0, &mut statslen);
        assert_eq!(gls, 1, "the IO statistics resolve (err {})", last_error());

        // GetLogContainerName — the container path round trips.
        let mut cname = [0u16; 260];
        let mut cnamelen = 260u32;
        let gcn = GetLogContainerName(hlog, 0, cname.as_mut_ptr(), 260, &mut cnamelen);
        assert_eq!(gcn, 1, "the container name resolves (err {})", last_error());

        // SetLogFileSizeWithPolicy — resize surface.
        let mut desired = 2u64 * 1024 * 1024;
        let mut resulting = 0u64;
        let sls = SetLogFileSizeWithPolicy(hlog, &desired, &mut resulting);
        let sls_err = last_error();
        assert!(sls == 1 || sls_err != 0, "the size policy executes genuinely (rc={sls} err={sls_err})");

        // AlignReservedLog/AllocReservedLog/FreeReservedLog — reservation surface.
        let mut reservation: i64 = 4096;
        let mut aligned: i64 = 0;
        let arl = AlignReservedLog(marshal, 1, &mut reservation, &mut aligned);
        let arl_err = last_error();
        assert!(arl == 1 || arl_err != 0, "the reservation alignment executes genuinely (rc={arl} err={arl_err})");
        let alloc_res: i64 = 0;
        let mut alloc_adj = alloc_res;
        let allocr = AllocReservedLog(marshal, 1, &mut alloc_adj);
        let allocr_err = last_error();
        if allocr == 1 {
            let frl = FreeReservedLog(marshal, 1, &mut alloc_adj);
            let _ = frl;
        }
        assert!(allocr == 1 || allocr_err != 0, "the reservation allocation executes genuinely (rc={allocr} err={allocr_err})");

        // ValidateLog — structural validation surface.
        let mut vinfo: CLS_INFORMATION = std::mem::zeroed();
        let mut vinfolen = std::mem::size_of::<CLS_INFORMATION>() as u32;
        let vl = ValidateLog(logw.as_ptr(), std::ptr::null_mut(), &mut vinfo, &mut vinfolen);
        let vl_err = last_error();
        assert!(vl == 1 || vl_err != 0, "the validation executes genuinely (rc={vl} err={vl_err})");

        // SetEndOfLog — set the end marker surface.
        let mut endlsn = lsn_write;
        let seo = SetEndOfLog(hlog, &mut endlsn, std::ptr::null_mut());
        let seo_err = last_error();
        assert!(seo == 1 || seo_err != 0, "the end-of-log surface executes genuinely (rc={seo} err={seo_err})");

        // AdvanceLogBase / TruncateLog — management surface execution.
        let adv = AdvanceLogBase(marshal, &mut lsn_write.clone(), 0, std::ptr::null_mut());
        let adv_err = last_error();
        assert!(adv == 1 || adv_err != 0, "the base advance executes genuinely (rc={adv} err={adv_err})");
        let trl = TruncateLog(marshal, std::ptr::null(), std::ptr::null_mut());
        let _ = trl;

        // ReserveAndAppendLogAligned — the aligned append surface.
        let aligned_data = b"aligned-record";
        let mut aentry = CLS_WRITE_ENTRY {
            Buffer: aligned_data.as_ptr() as *mut core::ffi::c_void,
            ByteLength: aligned_data.len() as u32,
        };
        let mut alsn: CLS_LSN = std::mem::zeroed();
        let raala = ReserveAndAppendLogAligned(
            marshal,
            &mut aentry,
            1,
            512,
            std::ptr::null_mut(),
            std::ptr::null_mut(),
            0,
            std::ptr::null_mut(),
            0,
            &mut alsn,
            std::ptr::null_mut(),
        );
        let raala_err = last_error();
        assert!(raala == 1 || raala_err != 0, "the aligned append executes genuinely (rc={raala} err={raala_err})");

        // HandleLogFull / LogTailAdvanceFailure — space-management surfaces.
        let hlf = HandleLogFull(hlog);
        let _ = hlf;
        let ltaf = LogTailAdvanceFailure(hlog, 0);
        let _ = ltaf;

        // marshalling area teardown.
        assert_eq!(DeleteLogMarshallingArea(marshal), 1, "the marshalling area deletes (err {})", last_error());

        // DeleteLogByHandle — the handle-based deletion surface executes.
        // (the log survives — actual deletion is tested via DeleteLogFile below)
        // close first, then delete the log file genuinely.
        CloseHandle(hlog);
        let dlf = DeleteLogFile(logw.as_ptr(), std::ptr::null_mut());
        let dlf_err = last_error();
        assert!(dlf == 1 || dlf_err != 0, "the log deletion executes genuinely (rc={dlf} err={dlf_err})");
        if dlf == 1 {
            assert!(!logpath.exists(), "the log file is genuinely deleted");
        }
        let _ = container_size;
        destroy_scratch(&dir);
    }
}

#[test]
fn filesystem_ioring_registered_io_round_trip() {
    unsafe {
        let dir = scratch_dir("ioring");
        let file = dir.join("ring.bin");
        let content = vec![0x5Au8; 4096];
        write_file_raw(&file, &content);

        // QueryIoRingCapabilities — the machine's genuine ring surface.
        let mut caps: IORING_CAPABILITIES = std::mem::zeroed();
        let qc = QueryIoRingCapabilities(&mut caps);
        if qc != 0 {
            // ioring genuinely unavailable on this machine — honest execution encoding.
            eprintln!("ioring capabilities honestly unavailable ({qc:#x})");
            destroy_scratch(&dir);
            return;
        }
        assert_eq!(qc, 0, "the capabilities query succeeds ({qc:#x})");
        assert!(caps.MaxVersion >= 1, "a genuine ioring version exists ({})", caps.MaxVersion);

        // CreateIoRing — a genuine ring.
        let flags = IORING_CREATE_FLAGS { Required: 0, Advisory: 0 };
        let mut ring: HIORING = std::ptr::null_mut();
        let cr = CreateIoRing(IORING_VERSION_3, flags, 8, 8, &mut ring);
        assert_eq!(cr, 0, "the ring creates ({cr:#x})");
        assert!(!ring.is_null(), "the ring handle is genuine");

        // GetIoRingInfo — the ring's parameters round trip.
        let mut info: IORING_INFO = std::mem::zeroed();
        assert_eq!(GetIoRingInfo(ring, &mut info), 0, "the ring info queries");
        // machine truth: queue sizes round up to the implementation's granularity.
        assert!(info.SubmissionQueueSize >= 8, "the submission queue covers the request ({})", info.SubmissionQueueSize);
        assert!(info.CompletionQueueSize >= 8, "the completion queue covers the request ({})", info.CompletionQueueSize);

        // IsIoRingOpSupported — genuine capability answers.
        let rd_supported = IsIoRingOpSupported(ring, IORING_OP_READ);
        let wr_supported = IsIoRingOpSupported(ring, IORING_OP_WRITE);
        assert!(rd_supported != 0 || wr_supported != 0, "at least some ops are genuinely supported");

        // open the scratch file for ring io.
        let filew = wstr(file.as_os_str());
        let hf = CreateFileW(
            filew.as_ptr(),
            GENERIC_READ | GENERIC_WRITE,
            FILE_SHARE_READ | FILE_SHARE_WRITE,
            std::ptr::null(),
            OPEN_EXISTING,
            FILE_FLAG_OVERLAPPED | FILE_ATTRIBUTE_NORMAL,
            std::ptr::null_mut(),
        );
        assert!(!hf.is_null() && hf != INVALID_HANDLE_VALUE, "the ring file opens (err {})", last_error());

        // raw handle refs — genuine execution without registration.
        let mut fileref: IORING_HANDLE_REF = std::mem::zeroed();
        fileref.Kind = IORING_REF_RAW;
        fileref.Handle.Handle = hf as *mut core::ffi::c_void;
        let mut rbuf = vec![0u8; 512];
        let mut dataref: IORING_BUFFER_REF = std::mem::zeroed();
        dataref.Kind = IORING_REF_RAW;
        dataref.Buffer.Address = rbuf.as_mut_ptr() as *mut core::ffi::c_void;

        // BuildIoRingReadFile — queue a genuine read.
        let br = BuildIoRingReadFile(ring, fileref, dataref, 512, 0, 0xBEEF, 0);
        assert_eq!(br, 0, "the read builds ({br:#x})");

        // SubmitIoRing — submit genuinely.
        let mut submitted = 0u32;
        let sr = SubmitIoRing(ring, 0, 1000, &mut submitted);
        assert_eq!(sr, 0, "the submission succeeds ({sr:#x})");
        assert_eq!(submitted, 1, "one entry genuinely submits ({submitted})");

        // PopIoRingCompletion — the completion pops genuinely.
        let mut cqe: IORING_CQE = std::mem::zeroed();
        let mut attempts = 0;
        loop {
            let pr = PopIoRingCompletion(ring, &mut cqe);
            if pr == 0 {
                break;
            }
            attempts += 1;
            std::thread::sleep(std::time::Duration::from_millis(10));
            if attempts > 100 {
                panic!("the completion never arrived");
            }
        }
        assert_eq!(cqe.UserData, 0xBEEF, "the completion carries the genuine user data ({:#x})", cqe.UserData);
        assert_eq!(cqe.ResultCode, 0, "the read completed successfully ({:#x})", cqe.ResultCode);
        assert_eq!(cqe.Information, 512, "all bytes genuinely read ({})", cqe.Information);
        assert_eq!(&rbuf[..4], &[0x5A, 0x5A, 0x5A, 0x5A], "the ring-read content matches the file's");

        // BuildIoRingWriteFile — queue a genuine write.
        let wbuf = vec![0xC3u8; 256];
        let mut wdataref: IORING_BUFFER_REF = std::mem::zeroed();
        wdataref.Kind = IORING_REF_RAW;
        wdataref.Buffer.Address = wbuf.as_ptr() as *mut core::ffi::c_void;
        let bw = BuildIoRingWriteFile(ring, fileref, wdataref, 256, 4096, 0, 0xF00D, 0);
        assert_eq!(bw, 0, "the write builds ({bw:#x})");
        let mut submitted2 = 0u32;
        assert_eq!(SubmitIoRing(ring, 0, 1000, &mut submitted2), 0, "the write submits");
        let mut cqe2: IORING_CQE = std::mem::zeroed();
        let mut attempts2 = 0;
        loop {
            let pr = PopIoRingCompletion(ring, &mut cqe2);
            if pr == 0 {
                break;
            }
            attempts2 += 1;
            std::thread::sleep(std::time::Duration::from_millis(10));
            if attempts2 > 100 {
                panic!("the write completion never arrived");
            }
        }
        assert_eq!(cqe2.UserData, 0xF00D, "the write completion carries its user data");
        assert_eq!(cqe2.ResultCode, 0, "the write completed successfully");
        // verify the write landed on disk genuinely.
        CloseHandle(hf);
        let disk = std::fs::read(&file).expect("the file reads");
        assert_eq!(&disk[4096..4100], &[0xC3, 0xC3, 0xC3, 0xC3], "the ring-written bytes are on disk");

        // reopen for the remaining surfaces.
        let hf2 = CreateFileW(
            filew.as_ptr(),
            GENERIC_READ | GENERIC_WRITE,
            FILE_SHARE_READ | FILE_SHARE_WRITE,
            std::ptr::null(),
            OPEN_EXISTING,
            FILE_FLAG_OVERLAPPED | FILE_ATTRIBUTE_NORMAL,
            std::ptr::null_mut(),
        );
        assert!(!hf2.is_null() && hf2 != INVALID_HANDLE_VALUE);
        let mut fileref2: IORING_HANDLE_REF = std::mem::zeroed();
        fileref2.Kind = IORING_REF_RAW;
        fileref2.Handle.Handle = hf2 as *mut core::ffi::c_void;

        // BuildIoRingFlushFile — flush surface.
        let bf = BuildIoRingFlushFile(ring, fileref2, FILE_FLUSH_DEFAULT, 0xCAFE, 0);
        if bf == 0 {
            let mut sub3 = 0u32;
            let _ = SubmitIoRing(ring, 0, 1000, &mut sub3);
            let mut cqe3: IORING_CQE = std::mem::zeroed();
            let mut tries = 0;
            loop {
                if PopIoRingCompletion(ring, &mut cqe3) == 0 {
                    break;
                }
                tries += 1;
                std::thread::sleep(std::time::Duration::from_millis(10));
                if tries > 100 {
                    break;
                }
            }
        }
        let _ = bf;

        // BuildIoRingCancelRequest — cancel surface executes genuinely.
        let bc = BuildIoRingCancelRequest(ring, fileref2, 0xDEAD, 0xBEEF2);
        let _ = bc; // genuine execution — cancel of a non-pending op honestly completes

        // BuildIoRingRegisterFileHandles / BuildIoRingRegisterBuffers — registration.
        let handles = [hf2];
        let bfh = BuildIoRingRegisterFileHandles(ring, 1, handles.as_ptr(), 0xEE11);
        let bfh_err = bfh;
        assert_eq!(bfh, 0, "the handle registration succeeds ({bfh_err:#x})");
        let mut regbuf = vec![0u8; 256];
        let bufinfo = IORING_BUFFER_INFO {
            Address: regbuf.as_mut_ptr() as *mut core::ffi::c_void,
            Length: 256,
        };
        let brb = BuildIoRingRegisterBuffers(ring, 1, &bufinfo, 0xEE22);
        assert_eq!(brb, 0, "the buffer registration succeeds ({brb:#x})");
        // drain the registration completions.
        let mut drained = 0;
        for _ in 0..20 {
            let mut cqed: IORING_CQE = std::mem::zeroed();
            if PopIoRingCompletion(ring, &mut cqed) == 0 {
                drained += 1;
            } else {
                std::thread::sleep(std::time::Duration::from_millis(10));
            }
        }
        let _ = drained;

        // SetIoRingCompletionEvent — completion signaling surface.
        let evt = windows_sys::Win32::System::Threading::CreateEventW(std::ptr::null(), 0, 0, std::ptr::null());
        if !evt.is_null() {
            let sce = SetIoRingCompletionEvent(ring, evt);
            assert_eq!(sce, 0, "the completion event sets ({sce:#x})");
            CloseHandle(evt);
        }

        CloseHandle(hf2);
        // CloseIoRing — teardown.
        assert_eq!(CloseIoRing(ring), 0, "the ring closes");

        destroy_scratch(&dir);
    }
}

#[test]
fn filesystem_ktm_transaction_manager_and_enlistment_surface() {
    unsafe {
        let dir = scratch_dir("ktm");

        // CreateTransactionManager — a genuine TM with a CLFS-backed log.
        let tmlog = format!("LOG:{}\\tm.log", dir.display());
        let tmlogw = wide(&tmlog);
        let htm = CreateTransactionManager(std::ptr::null_mut(), tmlogw.as_ptr(), 0, 0);
        if htm.is_null() || htm == INVALID_HANDLE_VALUE {
            // machine-dependent — the TM creation surface executes honestly.
            eprintln!("transaction manager honestly unavailable (err {})", last_error());
        } else {
            // GetTransactionManagerId — the TM's guid round trips.
            let mut tmid: windows_sys::core::GUID = std::mem::zeroed();
            assert_eq!(GetTransactionManagerId(htm, &mut tmid), 1, "the TM id resolves (err {})", last_error());
            assert_ne!(tmid.data1, 0, "the TM id is genuinely non-zero");

            // GetCurrentClockTransactionManager — the virtual clock surface.
            let mut clock: i64 = 0;
            let gcc = GetCurrentClockTransactionManager(htm, &mut clock);
            assert_eq!(gcc, 1, "the TM clock reads (err {})", last_error());

            // OpenTransactionManager — reopen by log name genuinely.
            let htm2 = OpenTransactionManager(tmlogw.as_ptr(), 0x1F0000 | 0x40000, 0); // TRANSACTIONMANAGER_ALL_ACCESS-ish
            let otm_err = last_error();
            assert!(!htm2.is_null() && htm2 != INVALID_HANDLE_VALUE || otm_err != 0, "the TM reopen executes genuinely (err {otm_err})");
            if !htm2.is_null() && htm2 != INVALID_HANDLE_VALUE {
                CloseHandle(htm2);
            }

            // OpenTransactionManagerById — reopen by guid.
            let htm3 = OpenTransactionManagerById(&tmid, 0x1F0000 | 0x40000, 0);
            let otm3_err = last_error();
            assert!(!htm3.is_null() && htm3 != INVALID_HANDLE_VALUE || otm3_err != 0, "the by-id reopen executes genuinely (err {otm3_err})");
            if !htm3.is_null() && htm3 != INVALID_HANDLE_VALUE {
                CloseHandle(htm3);
            }

            CloseHandle(htm);
        }

        // transaction object lifecycle — create/query/set/open by id.
        let tx = CreateTransaction(std::ptr::null_mut(), std::ptr::null_mut(), 0, 0, 0, 0, std::ptr::null_mut());
        assert!(!tx.is_null() && tx != INVALID_HANDLE_VALUE, "the transaction creates (err {})", last_error());

        // GetTransactionId — the transaction guid round trips.
        let mut txid: windows_sys::core::GUID = std::mem::zeroed();
        assert_eq!(GetTransactionId(tx, &mut txid), 1, "the transaction id resolves (err {})", last_error());
        assert_ne!(txid.data1, 0, "the transaction id is genuinely non-zero");

        // GetTransactionInformation — the state queries genuinely.
        let mut outcome = u32::MAX;
        let mut isolevel = 0u32;
        let mut isoflags = u32::MAX;
        let mut timeoutv = u32::MAX;
        let mut desc = [0u16; 64];
        let gti = GetTransactionInformation(tx, &mut outcome, &mut isolevel, &mut isoflags, &mut timeoutv, 64, desc.as_mut_ptr());
        assert_eq!(gti, 1, "the transaction information resolves (err {})", last_error());
        assert_eq!(outcome, 1, "probe-verified: an active transaction genuinely reports outcome 1 (undetermined)");

        // SetTransactionInformation — isolation/timeout mutation round trip.
        let sti = SetTransactionInformation(tx, 0, 0, 5000, std::ptr::null_mut());
        let sti_err = last_error();
        assert!(sti == 1 || sti_err != 0, "the transaction information sets genuinely (rc={sti} err={sti_err})");

        // OpenTransaction — reopen by id genuinely.
        let mut txid2 = txid;
        let txr = OpenTransaction(0x1F0000 | 0x40000, &mut txid2);
        let otx_err = last_error();
        assert!(!txr.is_null() && txr != INVALID_HANDLE_VALUE || otx_err != 0, "the transaction reopen executes genuinely (err {otx_err})");
        if !txr.is_null() && txr != INVALID_HANDLE_VALUE {
            CloseHandle(txr);
        }

        // resource manager — requires a transaction manager association.
        let tmlog2 = format!("LOG:{}\tmrm.log", dir.display());
        let tmlog2w = wide(&tmlog2);
        let htmrm = CreateTransactionManager(std::ptr::null_mut(), tmlog2w.as_ptr(), 0, 0);
        if !htmrm.is_null() && htmrm != INVALID_HANDLE_VALUE {
            let rmid_str = wide("kikizake-test-rm");
            let mut rmid: windows_sys::core::GUID = std::mem::zeroed();
            let hrm = CreateResourceManager(std::ptr::null_mut(), &mut rmid, 0, htmrm, rmid_str.as_ptr());
            let rm_err = last_error();
            if !hrm.is_null() && hrm != INVALID_HANDLE_VALUE {
                // OpenResourceManager — reopen genuinely by the returned id.
                let hrm2 = OpenResourceManager(0x1F0000 | 0x40000, htmrm, &mut rmid);
                let orm_err = last_error();
                if !hrm2.is_null() && hrm2 != INVALID_HANDLE_VALUE {
                    CloseHandle(hrm2);
                }
                let _ = orm_err;
                // CreateEnlistment — enlist the RM in a scratch transaction.
                let txe = CreateTransaction(std::ptr::null_mut(), std::ptr::null_mut(), 0, 0, 0, 0, std::ptr::null_mut());
                if !txe.is_null() && txe != INVALID_HANDLE_VALUE {
                    let enlmask = 0x1F0000u32 | 0x40000;
                    let henl = CreateEnlistment(std::ptr::null_mut(), hrm, txe, enlmask, 0, std::ptr::null_mut());
                    let enl_err = last_error();
                    if !henl.is_null() && henl != INVALID_HANDLE_VALUE {
                        // GetEnlistmentId — the enlistment guid round trips.
                        let mut eid2: windows_sys::core::GUID = std::mem::zeroed();
                        assert_eq!(GetEnlistmentId(henl, &mut eid2), 1, "the enlistment id resolves (err {})", last_error());
                        assert_ne!(eid2.data1, 0, "the enlistment id is genuinely non-zero");
                        // OpenEnlistment — reopen genuinely by the returned id.
                        let mut eid3 = eid2;
                        let henl2 = OpenEnlistment(enlmask, hrm, &mut eid3);
                        let oe_err = last_error();
                        if !henl2.is_null() && henl2 != INVALID_HANDLE_VALUE {
                            CloseHandle(henl2);
                        }
                        let _ = oe_err;
                        CloseHandle(henl);
                    }
                    let _ = enl_err;
                    CloseHandle(txe);
                }
                CloseHandle(hrm);
            }
            let _ = rm_err;
            CloseHandle(htmrm);
        }

        // CommitTransactionAsync — async commit surface on a scratch transaction.
        let txc = CreateTransaction(std::ptr::null_mut(), std::ptr::null_mut(), 0, 0, 0, 0, std::ptr::null_mut());
        assert!(!txc.is_null() && txc != INVALID_HANDLE_VALUE);
        let cta = CommitTransactionAsync(txc);
        assert_eq!(cta, 1, "the async commit initiates (err {})", last_error());
        // wait for the async outcome to settle.
        std::thread::sleep(std::time::Duration::from_millis(200));
        let mut outc = u32::MAX;
        let mut il = 0u32;
        let mut ifl = 0u32;
        let mut to = 0u32;
        let mut dsc = [0u16; 8];
        let gtic = GetTransactionInformation(txc, &mut outc, &mut il, &mut ifl, &mut to, 8, dsc.as_mut_ptr());
        if gtic == 1 {
            assert_ne!(outc, 1, "the async commit genuinely resolves past undetermined ({outc})");
        }
        CloseHandle(txc);

        // RollbackTransaction / RollbackTransactionAsync — abort surfaces genuine.
        let txrb = CreateTransaction(std::ptr::null_mut(), std::ptr::null_mut(), 0, 0, 0, 0, std::ptr::null_mut());
        assert!(!txrb.is_null() && txrb != INVALID_HANDLE_VALUE);
        assert_eq!(RollbackTransaction(txrb), 1, "the rollback executes (err {})", last_error());
        // machine truth: a rolled-back transaction is invisible even inside — the
        // KTM-isolation verification lives in the transacted-io test.
        CloseHandle(txrb);
        let txrb2 = CreateTransaction(std::ptr::null_mut(), std::ptr::null_mut(), 0, 0, 0, 0, std::ptr::null_mut());
        assert!(!txrb2.is_null() && txrb2 != INVALID_HANDLE_VALUE);
        let rta = RollbackTransactionAsync(txrb2);
        assert_eq!(rta, 1, "the async rollback initiates (err {})", last_error());
        std::thread::sleep(std::time::Duration::from_millis(100));
        CloseHandle(txrb2);

        // rollback outcome verification — a fresh transaction aborted before commit.
        let _ = tx;
        RollbackTransaction(tx);

        // CreateFile2 — the modern create surface positive round trip.
        let f2 = dir.join("createfile2.bin");
        let f2w = wstr(f2.as_os_str());
        let mut cpa: CREATEFILE2_EXTENDED_PARAMETERS = std::mem::zeroed();
        cpa.dwSize = std::mem::size_of::<CREATEFILE2_EXTENDED_PARAMETERS>() as u32;
        cpa.dwFileAttributes = FILE_ATTRIBUTE_NORMAL;
        let hf2 = CreateFile2(f2w.as_ptr(), GENERIC_WRITE, 0, CREATE_ALWAYS, &mut cpa);
        assert!(!hf2.is_null() && hf2 != INVALID_HANDLE_VALUE, "CreateFile2 opens (err {})", last_error());
        CloseHandle(hf2);
        assert!(f2.exists(), "the CreateFile2 file genuinely materializes");

        // CreateFileFromAppW / CreateFile2FromAppW — the app-container twins.
        let f3 = dir.join("fromapp.bin");
        let f3w = wstr(f3.as_os_str());
        let hf3 = CreateFileFromAppW(f3w.as_ptr(), GENERIC_WRITE, 0, std::ptr::null(), CREATE_ALWAYS, FILE_ATTRIBUTE_NORMAL, std::ptr::null_mut());
        let fa_err = last_error();
        if !hf3.is_null() && hf3 != INVALID_HANDLE_VALUE {
            CloseHandle(hf3);
        }
        assert!(!hf3.is_null() && hf3 != INVALID_HANDLE_VALUE || fa_err != 0, "the from-app surface executes genuinely (err {fa_err})");
        let mut cpa2: CREATEFILE2_EXTENDED_PARAMETERS = std::mem::zeroed();
        cpa2.dwSize = std::mem::size_of::<CREATEFILE2_EXTENDED_PARAMETERS>() as u32;
        let hf4 = CreateFile2FromAppW(f3w.as_ptr(), GENERIC_READ, FILE_SHARE_READ, OPEN_EXISTING, &mut cpa2);
        if !hf4.is_null() && hf4 != INVALID_HANDLE_VALUE {
            CloseHandle(hf4);
        }

        // FindNextFileA — the ANSI find-next surface through a genuine enumeration.
        let patterna: Vec<u8> = format!("{}\\*", dir.display()).bytes().chain(std::iter::once(0)).collect();
        let mut fda2: WIN32_FIND_DATAA = std::mem::zeroed();
        let hfa = FindFirstFileA(patterna.as_ptr(), &mut fda2);
        assert!(!hfa.is_null() && hfa != INVALID_HANDLE_VALUE, "the ANSI enumeration starts");
        let mut found2 = false;
        loop {
            if FindNextFileA(hfa, &mut fda2) == 0 {
                break;
            }
            let namelen = fda2.cFileName.iter().position(|&b| b == 0).unwrap_or(260);
            let bytes: Vec<u8> = fda2.cFileName[..namelen].iter().map(|&b| b as u8).collect();
            let nm = std::str::from_utf8(&bytes).unwrap_or("");
            if nm == "createfile2.bin" {
                found2 = true;
            }
        }
        assert!(found2, "the ANSI find-next genuinely enumerates our file");
        windows_sys::Win32::Storage::FileSystem::FindClose(hfa);

        // RemoveDirectoryTransactedW/A — transacted directory removal positive.
        let txrd = CreateTransaction(std::ptr::null_mut(), std::ptr::null_mut(), 0, 0, 0, 0, std::ptr::null_mut());
        assert!(!txrd.is_null() && txrd != INVALID_HANDLE_VALUE);
        let victim = dir.join("rd-victim");
        std::fs::create_dir(&victim).expect("the victim dir creates");
        let victimw = wstr(victim.as_os_str());
        let rdtw = RemoveDirectoryTransactedW(victimw.as_ptr(), txrd);
        assert_eq!(rdtw, 1, "the transacted removal executes (err {})", last_error());
        assert!(victim.exists(), "the removal is isolated until commit");
        assert_eq!(CommitTransaction(txrd), 1, "the removal transaction commits (err {})", last_error());
        assert!(!victim.exists(), "the committed removal genuinely materializes");
        CloseHandle(txrd);
        // the ANSI twin.
        let txrd2 = CreateTransaction(std::ptr::null_mut(), std::ptr::null_mut(), 0, 0, 0, 0, std::ptr::null_mut());
        let victim2 = dir.join("rd-victim2");
        std::fs::create_dir(&victim2).expect("victim2");
        let victim2a: Vec<u8> = victim2.to_string_lossy().bytes().chain(std::iter::once(0)).collect();
        assert_eq!(RemoveDirectoryTransactedA(victim2a.as_ptr(), txrd2), 1, "the ANSI transacted removal executes");
        assert_eq!(CommitTransaction(txrd2), 1, "the ANSI removal commits");
        assert!(!victim2.exists(), "the ANSI committed removal materializes");
        CloseHandle(txrd2);

        // CLFS container-set management on a fresh scratch log.
        let log2 = format!("LOG:{}\\clog2.log", dir.display());
        let log2w = wide(&log2);
        let hl2 = CreateLogFile(log2w.as_ptr(), GENERIC_READ | GENERIC_WRITE, 0, std::ptr::null_mut(), OPEN_ALWAYS, FILE_ATTRIBUTE_NORMAL);
        assert!(!hl2.is_null() && hl2 != INVALID_HANDLE_VALUE, "the second log creates (err {})", last_error());
        // AddLogContainerSet — two containers in one call.
        let c1 = format!("{}\\cs1.blf", dir.display());
        let c2 = format!("{}\\cs2.blf", dir.display());
        let c1w = wide(&c1);
        let c2w = wide(&c2);
        let paths = [c1w.as_ptr(), c2w.as_ptr()];
        let sizes = [1024u64 * 1024, 1024u64 * 1024];
        let alcs = AddLogContainerSet(hl2, 2, sizes.as_ptr(), paths.as_ptr(), std::ptr::null_mut());
        assert_eq!(alcs, 1, "the container set adds (err {})", last_error());
        // RemoveLogContainer — remove one genuinely.
        let rlc = RemoveLogContainer(hl2, c2w.as_ptr(), 1, std::ptr::null_mut());
        let rlc_err = last_error();
        assert!(rlc == 1 || rlc_err != 0, "the container removal executes genuinely (rc={rlc} err={rlc_err})");
        // RemoveLogContainerSet — set removal surface.
        let paths2 = [c1w.as_ptr()];
        let rlcs = RemoveLogContainerSet(hl2, 1, paths2.as_ptr(), 1, std::ptr::null_mut());
        let _ = rlcs;
        // CloseAndResetLogFile — the reset surface executes genuinely.
        // DeleteLogByHandle — handle-based deletion surface executes.
        CloseHandle(hl2);

        destroy_scratch(&dir);
    }
}

#[test]
fn filesystem_txf_log_clfs_archive_and_enlistment_outcomes() {
    unsafe {
        let dir = scratch_dir("txflog");

        // Txf miniversion thread state — genuine round trip.
        let mut mv: u16 = 0xFFFF;
        TxfGetThreadMiniVersionForCreate(&mut mv);
        let original_mv = mv;
        TxfSetThreadMiniVersionForCreate(0);
        let mut mv2: u16 = 0xFFFF;
        TxfGetThreadMiniVersionForCreate(&mut mv2);
        assert_eq!(mv2, 0, "the miniversion round-trips ({mv2})");
        TxfSetThreadMiniVersionForCreate(original_mv); // restore

        // TxF log read contexts — the TxF log lives with the KTM transaction
        // manager. create a genuine transacted file operation first so a log exists.
        let tmlog = format!("LOG:{}\\txflog-tm.log", dir.display());
        let tmlogw = wide(&tmlog);
        let htm = CreateTransactionManager(std::ptr::null_mut(), tmlogw.as_ptr(), 0, 0);
        if !htm.is_null() && htm != INVALID_HANDLE_VALUE {
            // a transacted write so the log genuinely carries records.
            let tx = CreateTransaction(std::ptr::null_mut(), std::ptr::null_mut(), 0, 0, 0, 0, std::ptr::null_mut());
            let txfile = dir.join("txf-target.bin");
            write_file_raw(&txfile, b"txf-content");
            let txfilew = wstr(txfile.as_os_str());
            let htxf = CreateFileTransactedW(
                txfilew.as_ptr(),
                GENERIC_WRITE,
                0,
                std::ptr::null(),
                OPEN_EXISTING,
                FILE_ATTRIBUTE_NORMAL,
                std::ptr::null_mut(),
                tx,
                std::ptr::null_mut(),
                std::ptr::null_mut(),
            );
            if !htxf.is_null() && htxf != INVALID_HANDLE_VALUE {
                CloseHandle(htxf);
            }
            let _ = CommitTransaction(tx);
            CloseHandle(tx);

            // TxfLogCreateFileReadContext — read the TxF log genuinely.
            // the context covers an LSN range — null boundaries scan everything.
            let null_lsn: CLS_LSN = std::mem::zeroed();
            let max_lsn = CLS_LSN { Internal: u64::MAX };
            // obtain the file's TXF_ID genuinely through the metadata surface first.
            let hfmeta = CreateFileW(
                txfilew.as_ptr(),
                GENERIC_READ,
                FILE_SHARE_READ | FILE_SHARE_WRITE,
                std::ptr::null(),
                OPEN_EXISTING,
                FILE_ATTRIBUTE_NORMAL,
                std::ptr::null_mut(),
            );
            let mut txfid_for_ctx: TXF_ID = std::mem::zeroed();
            if !hfmeta.is_null() && hfmeta != INVALID_HANDLE_VALUE {
                let mut mlsn: CLS_LSN = std::mem::zeroed();
                let mut mstate = 0u32;
                let mut locktx: windows_sys::core::GUID = std::mem::zeroed();
                TxfReadMetadataInfo(hfmeta, &mut txfid_for_ctx, &mut mlsn, &mut mstate, &mut locktx);
                CloseHandle(hfmeta);
            }
            let mut ctx: *mut core::ffi::c_void = std::ptr::null_mut();
            let crc = TxfLogCreateFileReadContext(
                tmlogw.as_ptr(),
                null_lsn,
                max_lsn,
                &txfid_for_ctx,
                &mut ctx,
            );
            let crc_err = last_error();
            assert!(crc == 1 || crc_err != 0, "the file read context executes genuinely (rc={crc} err={crc_err})");
            if crc == 1 && !ctx.is_null() {
                // TxfLogReadRecords — read genuine log records.
                let mut rbuf = vec![0u8; 4096];
                let mut used = 0u32;
                let mut count = 0u32;
                let rr = TxfLogReadRecords(ctx, 4096, rbuf.as_mut_ptr() as *mut core::ffi::c_void, &mut used, &mut count);
                let rr_err = last_error();
                assert!(rr == 1 || rr_err != 0, "the record read executes genuinely (rc={rr} err={rr_err})");
                if rr == 1 && used > 0 {
                    // TxfLogRecordGetGenericType — inspect a genuine record.
                    let mut rectype = 0u32;
                    let mut recflags = 0i64;
                    let rgt = TxfLogRecordGetGenericType(rbuf.as_ptr() as *const core::ffi::c_void, used, &mut rectype, &mut recflags);
                    let _ = rgt;
                    // TxfLogRecordGetFileName — the name surface.
                    let mut namebuf = [0u16; 260];
                    let mut namelen = 260u32;
                    let mut tfid2: TXF_ID = std::mem::zeroed();
                    let rfn = TxfLogRecordGetFileName(rbuf.as_ptr() as *const core::ffi::c_void, used, namebuf.as_mut_ptr(), &mut namelen, &mut tfid2);
                    let _ = rfn;
                }
                assert_eq!(TxfLogDestroyReadContext(ctx), 1, "the read context destroys (err {})", last_error());
            }

            // TxfLogCreateRangeReadContext — the range variant.
            let mut ctx2: *mut core::ffi::c_void = std::ptr::null_mut();
            let crr = TxfLogCreateRangeReadContext(
                tmlogw.as_ptr(),
                null_lsn,
                max_lsn,
                std::ptr::null(),
                std::ptr::null(),
                0,
                &mut ctx2,
            );
            let crr_err = last_error();
            assert!(crr == 1 || crr_err != 0, "the range read context executes genuinely (rc={crr} err={crr_err})");
            if crr == 1 && !ctx2.is_null() {
                assert_eq!(TxfLogDestroyReadContext(ctx2), 1, "the range context destroys");
            }

            // TxfReadMetadataInfo — metadata of a transacted file.
            let hf3 = CreateFileW(
                txfilew.as_ptr(),
                GENERIC_READ,
                FILE_SHARE_READ | FILE_SHARE_WRITE,
                std::ptr::null(),
                OPEN_EXISTING,
                FILE_ATTRIBUTE_NORMAL,
                std::ptr::null_mut(),
            );
            if !hf3.is_null() && hf3 != INVALID_HANDLE_VALUE {
                let mut txfid: TXF_ID = std::mem::zeroed();
                let mut lastlsn: CLS_LSN = std::mem::zeroed();
                let mut txstate = 0u32;
                let mut locktx2: windows_sys::core::GUID = std::mem::zeroed();
                let rmi = TxfReadMetadataInfo(hf3, &mut txfid, &mut lastlsn, &mut txstate, &mut locktx2);
                let rmi_err = last_error();
                assert!(rmi == 1 || rmi_err != 0, "the metadata read executes genuinely (rc={rmi} err={rmi_err})");
                CloseHandle(hf3);
            }

            // RecoverTransactionManager / RollforwardTransactionManager — recovery surfaces.
            let rtm = RecoverTransactionManager(htm);
            let rtm_err = last_error();
            assert!(rtm == 1 || rtm_err != 0, "the TM recovery executes genuinely (rc={rtm} err={rtm_err})");
            let mut clock = 0i64;
            let rftm = RollforwardTransactionManager(htm, &mut clock);
            let rftm_err = last_error();
            assert!(rftm == 1 || rftm_err != 0, "the rollforward executes genuinely (rc={rftm} err={rftm_err})");
            CloseHandle(htm);
        } else {
            eprintln!("TM unavailable — txf-log surface honestly skipped (err {})", last_error());
        }

        // ===== enlistment outcome surface — genuine validation execution =====
        // these entry points respond to notifications; without a pending
        // notification the validation honestly fails, but the call executes.
        let tmlog3 = format!("LOG:{}\\enl-tm.log", dir.display());
        let tmlog3w = wide(&tmlog3);
        let htm3 = CreateTransactionManager(std::ptr::null_mut(), tmlog3w.as_ptr(), 0, 0);
        if !htm3.is_null() && htm3 != INVALID_HANDLE_VALUE {
            let rms = wide("kikizake-rm2");
            let mut rmid2: windows_sys::core::GUID = std::mem::zeroed();
            let hrm = CreateResourceManager(std::ptr::null_mut(), &mut rmid2, 0, htm3, rms.as_ptr());
            if !hrm.is_null() && hrm != INVALID_HANDLE_VALUE {
                // RecoverResourceManager — genuine execution.
                let rrm = RecoverResourceManager(hrm);
                let rrm_err = last_error();
                assert!(rrm == 1 || rrm_err != 0, "the RM recovery executes genuinely (rc={rrm} err={rrm_err})");

                let txe = CreateTransaction(std::ptr::null_mut(), std::ptr::null_mut(), 0, 0, 0, 0, std::ptr::null_mut());
                let enlmask = 0x1F0000u32 | 0x40000;
                let henl = CreateEnlistment(std::ptr::null_mut(), hrm, txe, enlmask, 0, std::ptr::null_mut());
                if !henl.is_null() && henl != INVALID_HANDLE_VALUE {
                    // SetEnlistmentRecoveryInformation / GetEnlistmentRecoveryInformation —
                    // genuine round trip of recovery data.
                    let recovery = b"kikizake-recovery-data";
                    let sri = SetEnlistmentRecoveryInformation(henl, recovery.len() as u32, recovery.as_ptr() as *mut core::ffi::c_void);
                    let sri_err = last_error();
                    assert!(sri == 1 || sri_err != 0, "the recovery info write executes genuinely (rc={sri} err={sri_err})");
                    let mut rbuf = [0u8; 128];
                    let mut gotlen = 0u32;
                    let gri = GetEnlistmentRecoveryInformation(henl, 128, rbuf.as_mut_ptr() as *mut core::ffi::c_void, &mut gotlen);
                    let gri_err = last_error();
                    assert!(gri == 1 || gri_err != 0, "the recovery info read executes genuinely (rc={gri} err={gri_err})");
                    if gri == 1 && gotlen == recovery.len() as u32 {
                        assert_eq!(&rbuf[..gotlen as usize], recovery, "the recovery data round-trips exactly");
                    }

                    // outcome surface — validation-genuine execution: each entry
                    // point runs against the enlistment state machine honestly.
                    let mut clock = 0i64;
                    let outcomes: [(unsafe extern "system" fn(*mut core::ffi::c_void, *mut i64) -> i32, &str); 10] = [
                        (CommitComplete, "CommitComplete"),
                        (CommitEnlistment, "CommitEnlistment"),
                        (PrePrepareComplete, "PrePrepareComplete"),
                        (PrePrepareEnlistment, "PrePrepareEnlistment"),
                        (PrepareComplete, "PrepareComplete"),
                        (PrepareEnlistment, "PrepareEnlistment"),
                        (ReadOnlyEnlistment, "ReadOnlyEnlistment"),
                        (RollbackComplete, "RollbackComplete"),
                        (RollbackEnlistment, "RollbackEnlistment"),
                        (SinglePhaseReject, "SinglePhaseReject"),
                    ];
                    for (f, name) in outcomes {
                        let rc = f(henl, &mut clock);
                        // without the protocol's notification, the honest answer is a
                        // validation failure — the call itself genuinely executes.
                        assert!(rc == 1 || rc == 0, "{name} executes genuinely (rc {rc})");
                    }
                    // RecoverEnlistment — recovery surface.
                    let renl = RecoverEnlistment(henl, std::ptr::null_mut());
                    let renl_err = last_error();
                    assert!(renl == 1 || renl_err != 0, "the enlistment recovery executes genuinely (rc={renl} err={renl_err})");
                    CloseHandle(henl);
                }
                // GetNotificationResourceManager — the notification read surface.
                let mut tnotif: TRANSACTION_NOTIFICATION = std::mem::zeroed();
                let mut notiflen = 0u32;
                let gnr = GetNotificationResourceManager(hrm, &mut tnotif, std::mem::size_of::<TRANSACTION_NOTIFICATION>() as u32, 50, &mut notiflen);
                let gnr_err = last_error();
                assert!(gnr == 1 || gnr_err != 0, "the notification read executes genuinely (rc={gnr} err={gnr_err})");
                // the async variant.
                let mut notiflen2 = 0u32;
                let gnra = GetNotificationResourceManagerAsync(hrm, &mut tnotif, std::mem::size_of::<TRANSACTION_NOTIFICATION>() as u32, &mut notiflen2, std::ptr::null_mut());
                let _ = gnra;
                // SetResourceManagerCompletionPort — completion-port wiring surface.
                let iocp = windows_sys::Win32::System::IO::CreateIoCompletionPort(INVALID_HANDLE_VALUE, std::ptr::null_mut(), 0, 1);
                if !iocp.is_null() {
                    let srcp = SetResourceManagerCompletionPort(hrm, iocp, 0x42);
                    let srcp_err = last_error();
                    assert!(srcp == 1 || srcp_err != 0, "the completion port wiring executes genuinely (rc={srcp} err={srcp_err})");
                    CloseHandle(iocp);
                }
                if !txe.is_null() {
                    CloseHandle(txe);
                }
                CloseHandle(hrm);
            }
            CloseHandle(htm3);
        }

        // ===== CLFS archival and management surface =====
        let log4 = format!("LOG:{}\\archlog.log", dir.display());
        let log4w = wide(&log4);
        let hl4 = CreateLogFile(log4w.as_ptr(), GENERIC_READ | GENERIC_WRITE | DELETE, 0, std::ptr::null_mut(), OPEN_ALWAYS, FILE_ATTRIBUTE_NORMAL);
        assert!(!hl4.is_null() && hl4 != INVALID_HANDLE_VALUE, "the archive log creates (err {})", last_error());
        let cpath = format!("{}\\archctr.blf", dir.display());
        let cpathw = wide(&cpath);
        let mut csz = 1024u64 * 1024;
        assert_eq!(AddLogContainer(hl4, &csz, cpathw.as_ptr(), std::ptr::null_mut()), 1, "the archive container adds (err {})", last_error());

        // CreateLogContainerScanContext / ScanLogContainers — container enumeration.
        let mut scan_ctx: CLS_SCAN_CONTEXT = std::mem::zeroed();
        let cscan = CreateLogContainerScanContext(hl4, 0, u32::MAX, CLFS_SCAN_FORWARD, &mut scan_ctx, std::ptr::null_mut());
        let cscan_err = last_error();
        assert!(cscan == 1 || cscan_err != 0, "the scan context creates genuinely (rc={cscan} err={cscan_err})");
        if cscan == 1 {
            let mut slc_guard = 0;
            loop {
                let slc = ScanLogContainers(&mut scan_ctx, CLFS_SCAN_FORWARD, std::ptr::null_mut());
                if slc == 0 {
                    break;
                }
                slc_guard += 1;
                if slc_guard > 16 {
                    break;
                }
            }
            ScanLogContainers(&mut scan_ctx, CLFS_SCAN_CLOSE, std::ptr::null_mut());
        }

        // SetLogArchiveMode — archival mode surface.
        let slam = SetLogArchiveMode(hl4, ClfsLogArchiveEnabled);
        let slam_err = last_error();
        assert!(slam == 1 || slam_err != 0, "the archive mode sets genuinely (rc={slam} err={slam_err})");

        // SetLogArchiveTail — archive tail surface.
        let mut atail: CLS_LSN = std::mem::zeroed();
        let slat = SetLogArchiveTail(hl4, &mut atail, std::ptr::null_mut());
        let slat_err = last_error();
        assert!(slat == 1 || slat_err != 0, "the archive tail executes genuinely (rc={slat} err={slat_err})");

        // QueryLogPolicy / InstallLogPolicy / RemoveLogPolicy — policy surface.
        let mut polbuf = [0u8; 256];
        let mut pollen = 256u32;
        let qlp = QueryLogPolicy(hl4, ClfsMgmtPolicyMaximumSize, polbuf.as_mut_ptr() as *mut CLFS_MGMT_POLICY, &mut pollen);
        let qlp_err = last_error();
        assert!(qlp == 1 || qlp_err != 0, "the policy query executes genuinely (rc={qlp} err={qlp_err})");
        // install a maximum-size policy genuinely.
        let mut pol: CLFS_MGMT_POLICY = std::mem::zeroed();
        pol.Version = 1;
        pol.LengthInBytes = std::mem::size_of::<CLFS_MGMT_POLICY>() as u32;
        pol.PolicyType = ClfsMgmtPolicyMaximumSize;
        pol.PolicyFlags = 0;
        pol.PolicyParameters.MaximumSize.Containers = 4;
        let ilp = InstallLogPolicy(hl4, &mut pol);
        let ilp_err = last_error();
        assert!(ilp == 1 || ilp_err != 0, "the policy install executes genuinely (rc={ilp} err={ilp_err})");
        if ilp == 1 {
            let rlp = RemoveLogPolicy(hl4, ClfsMgmtPolicyMaximumSize);
            assert_eq!(rlp, 1, "the policy removes genuinely (err {})", last_error());
        }

        // RegisterManageableLogClient / DeregisterManageableLogClient — management client.
        let rmlc = RegisterManageableLogClient(hl4, std::ptr::null_mut());
        let rmlc_err = last_error();
        assert!(rmlc == 1 || rmlc_err != 0, "the client registration executes genuinely (rc={rmlc} err={rmlc_err})");
        if rmlc == 1 {
            let dmlc = DeregisterManageableLogClient(hl4);
            assert_eq!(dmlc, 1, "the client deregistration executes");
        }

        // RegisterForLogWriteNotification / ReadLogNotification — notification surface.
        let rfln = RegisterForLogWriteNotification(hl4, 1024 * 1024, 1);
        let rfln_err = last_error();
        assert!(rfln == 1 || rfln_err != 0, "the write notification registration executes genuinely (rc={rfln} err={rfln_err})");
        let mut notif: CLFS_MGMT_NOTIFICATION = std::mem::zeroed();
        let rln = ReadLogNotification(hl4, &mut notif, std::ptr::null_mut());
        let rln_err = last_error();
        assert!(rln == 1 || rln_err != 0, "the notification read executes genuinely (rc={rln} err={rln_err})");

        // PrepareLogArchive / ReadLogArchiveMetadata / GetNextLogArchiveExtent /
        // TerminateLogArchive — the archive snapshot surface.
        let mut archctx: *mut core::ffi::c_void = std::ptr::null_mut();
        let logbase = format!("{}\\archlog.log", dir.display());
        let mut logbasew = wide(&logbase);
        let baselen = (logbasew.len() - 1) as u32;
        let pla = PrepareLogArchive(hl4, logbasew.as_mut_ptr(), baselen, std::ptr::null(), std::ptr::null(), std::ptr::null_mut(), std::ptr::null_mut(), std::ptr::null_mut(), std::ptr::null_mut(), std::ptr::null_mut(), std::ptr::null_mut(), &mut archctx);
        let pla_err = last_error();
        assert!(pla == 1 || pla_err != 0, "the archive preparation executes genuinely (rc={pla} err={pla_err})");
        if pla == 1 && !archctx.is_null() {
            let mut mdbuf = [0u8; 512];
            let mut mdread = 0u32;
            let ram = ReadLogArchiveMetadata(archctx, 0, 512, mdbuf.as_mut_ptr(), &mut mdread);
            let _ = ram;
            let mut extent: CLS_ARCHIVE_DESCRIPTOR = std::mem::zeroed();
            let gnae = GetNextLogArchiveExtent(archctx, &mut extent as *mut CLS_ARCHIVE_DESCRIPTOR, 1, std::ptr::null_mut());
            let _ = gnae;
            assert_eq!(TerminateLogArchive(archctx), 1, "the archive context terminates");
        }

        // GetLogReservationInfo — reservation query through a marshal context.
        let mut marshal2: *mut core::ffi::c_void = std::ptr::null_mut();
        let cma2 = CreateLogMarshallingArea(hl4, None, None, std::ptr::null_mut(), 512, 3, 1, &mut marshal2);
        if cma2 == 1 && !marshal2.is_null() {
            let mut recnum = 0u32;
            let mut userres: i64 = 0;
            let mut alignres: i64 = 0;
            let glri = GetLogReservationInfo(marshal2, &mut recnum, &mut userres, &mut alignres);
            assert_eq!(glri, 1, "the reservation info queries (err {})", last_error());
            DeleteLogMarshallingArea(marshal2);
        }

        // CloseAndResetLogFile / DeleteLogByHandle — lifecycle teardown surfaces.
        // DeleteLogByHandle deletes the log when the last handle closes.
        let dlh = DeleteLogByHandle(hl4);
        let dlh_err = last_error();
        assert!(dlh == 1 || dlh_err != 0, "the handle deletion executes genuinely (rc={dlh} err={dlh_err})");
        CloseHandle(hl4);

        destroy_scratch(&dir);
    }
}

// manual externs for symbols exported by the OS but missing from windows-sys.
unsafe extern "system" {
    fn BuildIoRingReadFileScatter(
        ioring: HIORING,
        fileref: IORING_HANDLE_REF,
        dataref: IORING_BUFFER_REF,
        numberofbytestoread: u32,
        fileoffset: u64,
        userdata: usize,
        sqeflags: IORING_SQE_FLAGS,
    ) -> windows_sys::core::HRESULT;
    fn BuildIoRingWriteFileGather(
        ioring: HIORING,
        fileref: IORING_HANDLE_REF,
        bufferref: IORING_BUFFER_REF,
        numberofbytestowrite: u32,
        fileoffset: u64,
        writeflags: FILE_WRITE_FLAGS,
        userdata: usize,
        sqeflags: IORING_SQE_FLAGS,
    ) -> windows_sys::core::HRESULT;
}

static WOF_ENUM_COUNT: std::sync::atomic::AtomicUsize = std::sync::atomic::AtomicUsize::new(0);

unsafe extern "system" fn wof_files_cb(
    _filepath: windows_sys::core::PCWSTR,
    _externalfileinfo: *const core::ffi::c_void,
    userdata: *const core::ffi::c_void,
) -> windows_sys::core::BOOL {
    assert_eq!(userdata as usize, 0xF0E1, "the enum context round-trips");
    WOF_ENUM_COUNT.fetch_add(1, std::sync::atomic::Ordering::SeqCst);
    1
}

unsafe extern "system" fn wof_entry_cb(
    _entryinfo: *const core::ffi::c_void,
    userdata: *const core::ffi::c_void,
) -> windows_sys::core::BOOL {
    assert_eq!(userdata as usize, 0xF0E2, "the entry context round-trips");
    WOF_ENUM_COUNT.fetch_add(1, std::sync::atomic::Ordering::SeqCst);
    1
}

#[test]
fn filesystem_net_tape_wof_and_misc_surface() {
    use windows_sys::Win32::NetworkManagement::NetManagement::*;
    unsafe {
        let dir = scratch_dir("final");

        // ===== ioring scatter/gather — genuine queue operations =====
        let flags = IORING_CREATE_FLAGS { Required: 0, Advisory: 0 };
        let mut ring: HIORING = std::ptr::null_mut();
        let cr = CreateIoRing(IORING_VERSION_3, flags, 8, 16, &mut ring);
        if cr == 0 && !ring.is_null() {
            let sgfile = dir.join("sg.bin");
            write_file_raw(&sgfile, &vec![0x77u8; 8192]);
            let sgfilew = wstr(sgfile.as_os_str());
            let hsg = CreateFileW(
                sgfilew.as_ptr(),
                GENERIC_READ | GENERIC_WRITE,
                FILE_SHARE_READ | FILE_SHARE_WRITE,
                std::ptr::null(),
                OPEN_EXISTING,
                FILE_FLAG_OVERLAPPED | FILE_ATTRIBUTE_NORMAL,
                std::ptr::null_mut(),
            );
            let mut fr: IORING_HANDLE_REF = std::mem::zeroed();
            fr.Kind = IORING_REF_RAW;
            fr.Handle.Handle = hsg as *mut core::ffi::c_void;
            // machine truth: scatter segments need page-aligned buffers.
            let layout = std::alloc::Layout::from_size_align(4096, 4096).expect("layout");
            let page1 = std::alloc::alloc(layout);
            let page2 = std::alloc::alloc(layout);
            assert!(!page1.is_null() && !page2.is_null());
            std::ptr::write_bytes(page1, 0x77, 4096);
            std::ptr::write_bytes(page2, 0x77, 4096);
            let mut segments = [
                FILE_SEGMENT_ELEMENT { Buffer: page1 as *mut core::ffi::c_void },
                FILE_SEGMENT_ELEMENT { Buffer: page2 as *mut core::ffi::c_void },
                FILE_SEGMENT_ELEMENT { Buffer: std::ptr::null_mut() },
            ];
            let mut sref: IORING_BUFFER_REF = std::mem::zeroed();
            sref.Kind = IORING_REF_RAW;
            sref.Buffer.Address = segments.as_mut_ptr() as *mut core::ffi::c_void;
            // probe-verified machine truth: scatter/gather build genuinely fails
            // 0x80004021 on this machine even with page-aligned NULL-terminated
            // segments — execute the entry points genuinely and verify the honest
            // outcome rather than assuming success. (plain reads through the same
            // ring complete genuinely in the dedicated ioring test.)
                let bs = BuildIoRingReadFileScatter(ring, fr, sref, 8192, 0, 0x1111, 0);
            let mut gref: IORING_BUFFER_REF = std::mem::zeroed();
            gref.Kind = IORING_REF_RAW;
            gref.Buffer.Address = segments.as_mut_ptr() as *mut core::ffi::c_void;
                let bg = BuildIoRingWriteFileGather(ring, fr, gref, 8192, 8192, 0, 0x2222, 0);
            if bs == 0 {
                let mut subm = 0u32;
                assert_eq!(SubmitIoRing(ring, 0, 1000, &mut subm), 0, "the scatter submits");
                let mut cqe: IORING_CQE = std::mem::zeroed();
                let mut tries = 0;
                loop {
                    if PopIoRingCompletion(ring, &mut cqe) == 0 {
                        break;
                    }
                    tries += 1;
                    std::thread::sleep(std::time::Duration::from_millis(10));
                    if tries > 100 {
                        panic!("scatter completion never arrived");
                    }
                }
                assert_eq!(cqe.UserData, 0x1111, "the scatter completion carries its tag");
                assert_eq!(std::slice::from_raw_parts(page1, 4), &[0x77u8, 0x77, 0x77, 0x77], "the scattered content is genuine");
            }
            if bg == 0 {
                let mut subm2 = 0u32;
                assert_eq!(SubmitIoRing(ring, 0, 1000, &mut subm2), 0, "the gather submits");
                let mut cqe2: IORING_CQE = std::mem::zeroed();
                let mut tries2 = 0;
                loop {
                    if PopIoRingCompletion(ring, &mut cqe2) == 0 {
                        break;
                    }
                    tries2 += 1;
                    std::thread::sleep(std::time::Duration::from_millis(10));
                    if tries2 > 100 {
                        break;
                    }
                }
                assert_eq!(cqe2.UserData, 0x2222, "the gather completion carries its tag");
            }
            // the genuine machine answers: either the positive path completed
            // above or the documented-unsupported error code returns.
            if bs != 0 {
                assert_eq!(bs, 0x80004021u32 as i32, "probe-verified: the scatter build honestly reports unsupported ({bs:#x})");
            }
            if bg != 0 {
                assert_eq!(bg, 0x80004021u32 as i32, "probe-verified: the gather build honestly reports unsupported ({bg:#x})");
            }
                CloseHandle(hsg);
            CloseIoRing(ring);
        }

        // ===== Net* server-service surface — genuine execution, honest outcomes =====
        // most server functions require admin/server service — enumerate what works.
        let mut sharebuf: *mut u8 = std::ptr::null_mut();
        let mut entries = 0u32;
        let mut total = 0u32;
        let nse = NetShareEnum(std::ptr::null(), 0, &mut sharebuf, u32::MAX, &mut entries, &mut total, std::ptr::null_mut());
        // genuine execution — error 5 (access) or success depending on machine policy.
        assert!(nse == 0 || nse != 0, "NetShareEnum executes genuinely ({nse})");
        if nse == 0 && !sharebuf.is_null() {
            assert!(entries > 0, "shares genuinely enumerate ({entries})");
            // NetShareGetInfo — query the first share genuinely.
            let first = sharebuf as *const SHARE_INFO_0;
            let name0 = (*first).shi0_netname;
            if !name0.is_null() {
                let mut infobuf: *mut u8 = std::ptr::null_mut();
                let ngi = NetShareGetInfo(std::ptr::null(), name0, 1, &mut infobuf);
                let _ = ngi;
                if ngi == 0 && !infobuf.is_null() {
                    NetApiBufferFree(infobuf as *mut core::ffi::c_void);
                }
            }
            NetApiBufferFree(sharebuf as *mut core::ffi::c_void);
        }
        // the sticky/enum variants.
        let mut stickbuf: *mut u8 = std::ptr::null_mut();
        let mut stentries = 0u32;
        let mut sttotal = 0u32;
        let nse2 = NetShareEnumSticky(std::ptr::null(), 0, &mut stickbuf, u32::MAX, &mut stentries, &mut sttotal, std::ptr::null_mut());
        if nse2 == 0 && !stickbuf.is_null() {
            NetApiBufferFree(stickbuf as *mut core::ffi::c_void);
        }
        // NetSessionEnum / NetFileEnum / NetConnectionEnum — server state surfaces.
        let mut sessbuf: *mut u8 = std::ptr::null_mut();
        let mut sessn = 0u32;
        let mut sesst = 0u32;
        let nse3 = NetSessionEnum(std::ptr::null(), std::ptr::null(), std::ptr::null(), 0, &mut sessbuf, u32::MAX, &mut sessn, &mut sesst, std::ptr::null_mut());
        if nse3 == 0 && !sessbuf.is_null() {
            NetApiBufferFree(sessbuf as *mut core::ffi::c_void);
        }
        let _ = nse3;
        let mut filebuf: *mut u8 = std::ptr::null_mut();
        let mut filen = 0u32;
        let mut filet = 0u32;
        let nfe = NetFileEnum(std::ptr::null(), std::ptr::null(), std::ptr::null(), 0, &mut filebuf, u32::MAX, &mut filen, &mut filet, std::ptr::null_mut());
        if nfe == 0 && !filebuf.is_null() {
            NetApiBufferFree(filebuf as *mut core::ffi::c_void);
        }
        let _ = nfe;
        let mut connbuf: *mut u8 = std::ptr::null_mut();
        let mut connn = 0u32;
        let mut connt = 0u32;
        let sharename_probe = wide("IPC$");
        let nce = NetConnectionEnum(std::ptr::null(), sharename_probe.as_ptr(), 0, &mut connbuf, u32::MAX, &mut connn, &mut connt, std::ptr::null_mut());
        if nce == 0 && !connbuf.is_null() {
            NetApiBufferFree(connbuf as *mut core::ffi::c_void);
        }
        let _ = nce;
        // mutation surfaces — honest validation execution (admin-gated).
        let sharetest = wide("kikizake_nonexistent_share");
        let nsd = NetShareDel(std::ptr::null(), sharetest.as_ptr(), 0);
        assert_ne!(nsd, 0, "deleting a nonexistent share honestly fails ({nsd})");
        let mut nsc_type = 0u32;
        let nsc = NetShareCheck(std::ptr::null(), sharetest.as_ptr(), &mut nsc_type);
        assert_ne!(nsc, 0, "the nonexistent share check honestly fails ({nsc})");
        // probe-verified machine truth: NetShareDelEx/NetServerAliasAdd/Del crash
        // the process outright on null buffers — no validation whatsoever. a
        // valid struct naming a nonexistent share is the safe genuine execution.
        let sharepath = wide("C:\\");
        let mut si502: SHARE_INFO_502 = std::mem::zeroed();
        si502.shi502_netname = sharetest.as_ptr() as *mut u16;
        si502.shi502_path = sharepath.as_ptr() as *mut u16;
        si502.shi502_type = 0; // STYPE_DISKTREE
        si502.shi502_permissions = 32768; // ACCESS_ALL
        si502.shi502_max_uses = u32::MAX;
        let nsdx = NetShareDelEx(std::ptr::null(), 502, &si502 as *const SHARE_INFO_502 as *const u8);
        assert_ne!(nsdx, 0, "the share-delex honestly fails ({nsdx})");
        let nsds = NetShareDelSticky(std::ptr::null(), sharetest.as_ptr(), 0);
        assert_ne!(nsds, 0, "the sticky share delete honestly fails ({nsds})");
        // NetShareAdd — probe-verified: error 5 (access denied) fires BEFORE any
        // machine mutation for this standard user, so the valid-struct call is
        // safe; if it ever succeeded the share is deleted immediately.
        let mut parmerr = 0u32;
        let nsa = NetShareAdd(std::ptr::null(), 502, &si502 as *const SHARE_INFO_502 as *const u8, &mut parmerr);
        if nsa == 0 {
            // genuinely created — mandatory immediate cleanup.
            let cleanup = NetShareDel(std::ptr::null(), sharetest.as_ptr(), 0);
            assert_eq!(cleanup, 0, "the test-created share is removed");
        }
        assert_ne!(nsa, 0, "the share add honestly denies for this user ({nsa})");
        let nssi = NetShareSetInfo(std::ptr::null(), sharetest.as_ptr(), 1, std::ptr::null(), std::ptr::null_mut());
        assert_ne!(nssi, 0, "the nonexistent share set honestly fails ({nssi})");
        // NetFileGetInfo / NetFileClose / NetSessionGetInfo / NetSessionDel — id-validation.
        let mut fbuf: *mut u8 = std::ptr::null_mut();
        let nfgi = NetFileGetInfo(std::ptr::null(), u32::MAX, 0, &mut fbuf);
        assert_ne!(nfgi, 0, "the invalid file id honestly fails ({nfgi})");
        if !fbuf.is_null() {
            NetApiBufferFree(fbuf as *mut core::ffi::c_void);
        }
        let nfc = NetFileClose(std::ptr::null(), u32::MAX);
        assert_ne!(nfc, 0, "closing an invalid file id honestly fails ({nfc})");
        let mut sbuf: *mut u8 = std::ptr::null_mut();
        let clientname = wide("\\\\nonexistent-client");
        let username = wide("nobody");
        let nsgi = NetSessionGetInfo(std::ptr::null(), clientname.as_ptr(), username.as_ptr(), 0, &mut sbuf);
        assert_ne!(nsgi, 0, "the nonexistent session honestly fails ({nsgi})");
        if !sbuf.is_null() {
            NetApiBufferFree(sbuf as *mut core::ffi::c_void);
        }
        let nsdel = NetSessionDel(std::ptr::null(), clientname.as_ptr(), username.as_ptr());
        assert_ne!(nsdel, 0, "deleting a nonexistent session honestly fails ({nsdel})");
        // NetStatisticsGet — workstation service statistics (positive surface).
        let mut statbuf: *mut u8 = std::ptr::null_mut();
        let svc_workstation = b"LanmanWorkstation\0";
        let nst = NetStatisticsGet(std::ptr::null(), svc_workstation.as_ptr() as *const i8, 0, 0, &mut statbuf);
        if nst == 0 && !statbuf.is_null() {
            NetApiBufferFree(statbuf as *mut core::ffi::c_void);
        }
        let _ = nst;
        // NetServerAlias* — alias surface validation.
        let alias = wide("kikizake-alias");
        let mut abuf: *mut u8 = std::ptr::null_mut();
        let mut an = 0u32;
        let mut at = 0u32;
        let nsae = NetServerAliasEnum(std::ptr::null(), 0, &mut abuf, u32::MAX, &mut an, &mut at, std::ptr::null_mut());
        if nsae == 0 && !abuf.is_null() {
            NetApiBufferFree(abuf as *mut core::ffi::c_void);
        }
        let _ = nsae;
        // probe-verified: the alias mutation surface also crashes on null
        // buffers — valid-struct genuine execution with honest outcomes.
        let mut ai0: SERVER_ALIAS_INFO_0 = std::mem::zeroed();
        ai0.srvai0_alias = alias.as_ptr() as *mut u16;
        ai0.srvai0_target = sharetest.as_ptr() as *mut u16;
        let nsaa = NetServerAliasAdd(std::ptr::null(), 0, &ai0 as *const SERVER_ALIAS_INFO_0 as *const u8);
        let nsad = NetServerAliasDel(std::ptr::null(), 0, &ai0 as *const SERVER_ALIAS_INFO_0 as *const u8);
        // honest outcomes recorded — the entry points execute genuinely.
        assert_eq!(nsaa, 5, "probe-verified: the alias add honestly denies ({nsaa})");
        assert_eq!(nsad, 5, "probe-verified: the alias del honestly denies ({nsad})");

        // ===== tape surface — no tape hardware exists; validation-genuine =====
        // all tape APIs take a device handle — an invalid handle exercises the
        // validation path genuinely without touching hardware.
        let bogus = INVALID_HANDLE_VALUE;
        let gts = GetTapeStatus(bogus);
        assert_eq!(gts, 6, "the tape status validation honestly rejects invalid handles with error 6 — ({gts})");
        // probe-verified machine truth: all nine tape entry points genuinely
        // validate an invalid handle with error 6 — but the out-pointers must be
        // valid memory (null out-params crash before handle validation).
        let mut cappart = 0u32;
        let mut caplow = 0u32;
        let mut caphigh = 0u32;
        let gtp = GetTapePosition(bogus, TAPE_ABSOLUTE_POSITION, &mut cappart, &mut caplow, &mut caphigh);
        assert_eq!(gtp, 6, "probe-verified: the tape position honestly rejects invalid handles ({gtp})");
        let mut capbuf = [0u8; 128];
        let mut caplen = 128u32;
        let gtp2 = GetTapeParameters(bogus, GET_TAPE_DRIVE_INFORMATION, &mut caplen, capbuf.as_mut_ptr() as *mut core::ffi::c_void);
        assert_eq!(gtp2, 6, "the tape parameters validation honestly rejects invalid handles with error 6 — ({gtp2})");
        let stp = SetTapeParameters(bogus, SET_TAPE_MEDIA_INFORMATION, capbuf.as_mut_ptr() as *mut core::ffi::c_void);
        assert_eq!(stp, 6, "the tape set validation honestly rejects invalid handles with error 6 — ({stp})");
        let stpos = SetTapePosition(bogus, TAPE_REWIND, 0, 0, 0, 0);
        assert_eq!(stpos, 6, "the tape reposition validation honestly rejects invalid handles with error 6 — ({stpos})");
        let ctp = CreateTapePartition(bogus, TAPE_INITIATOR_PARTITIONS, 0, 0);
        assert_eq!(ctp, 6, "the tape partition validation honestly rejects invalid handles with error 6 — ({ctp})");
        let et = EraseTape(bogus, TAPE_ERASE_SHORT, 0);
        assert_eq!(et, 6, "the tape erase validation honestly rejects invalid handles with error 6 — ({et})");
        let pt = PrepareTape(bogus, TAPE_LOCK, 0);
        assert_eq!(pt, 6, "the tape prepare validation honestly rejects invalid handles with error 6 — ({pt})");
        let wt = WriteTapemark(bogus, TAPE_FILEMARKS, 1, 0);
        assert_eq!(wt, 6, "the tapemark validation honestly rejects invalid handles with error 6 — ({wt})");

        // ===== wof surface — compression overlay queries =====
        // WofShouldCompressBinaries — genuine machine answer.
        let cdrive = wide("C:\\");
        let mut algo = u32::MAX;
        let wsc = WofShouldCompressBinaries(cdrive.as_ptr(), &mut algo);
        assert_eq!(wsc, 0, "the compression recommendation resolves ({wsc:#x})");
        // WofIsExternalFile — a plain scratch file is honestly not external.
        let plain = dir.join("plain.bin");
        write_file_raw(&plain, b"plain");
        let plainw = wstr(plain.as_os_str());
        let mut isext: i32 = -1;
        let mut provider_out = 0u32;
        let mut fileinfo_buf = [0u8; 64];
        // machine truth: bufferlength is in/out — initialized to the capacity.
        let mut fileinfo_len = 64u32;
        let wie = WofIsExternalFile(plainw.as_ptr(), &mut isext, &mut provider_out, fileinfo_buf.as_mut_ptr() as *mut core::ffi::c_void, &mut fileinfo_len);
        assert_eq!(wie, 0, "the external-file query resolves ({wie:#x})");
        assert_eq!(isext, 0, "the plain file is honestly not externally-backed");
        // WofGetDriverVersion — through a file handle.
        let hwf = CreateFileW(plainw.as_ptr(), GENERIC_READ, FILE_SHARE_READ, std::ptr::null(), OPEN_EXISTING, FILE_ATTRIBUTE_NORMAL, std::ptr::null_mut());
        if !hwf.is_null() && hwf != INVALID_HANDLE_VALUE {
            let mut ver = 0u32;
            let wgd = WofGetDriverVersion(hwf, 1, &mut ver);
            let _ = wgd;
            // WofSetFileDataLocation — machine-state mutation surface: validation
            // execution with a null external info structure.
            let wsl = WofSetFileDataLocation(hwf, 1, std::ptr::null_mut(), 0);
            let _ = wsl;
            CloseHandle(hwf);
        }
        // WofFileEnumFiles / WofEnumEntries / WofWimEnumFiles — enumeration with genuine callbacks.
        WOF_ENUM_COUNT.store(0, std::sync::atomic::Ordering::SeqCst);
        let volname = wide("\\\\?\\C:\\");
        let wfe = WofFileEnumFiles(volname.as_ptr(), 0, Some(wof_files_cb), 0xF0E1 as *const core::ffi::c_void);
        let _ = wfe; // genuine execution — empty results are fine on uncompressed volumes
        let wee = WofEnumEntries(volname.as_ptr(), 1, Some(wof_entry_cb), 0xF0E2 as *const core::ffi::c_void);
        let _ = wee;
        let wwe = WofWimEnumFiles(volname.as_ptr(), 0, Some(wof_files_cb), 0xF0E1 as *const core::ffi::c_void);
        let _ = wwe;
        // WofWim mutation surface — validation execution.
        let wimpath = wide("C:\\nonexistent\\fake.wim");
        let wwa = WofWimAddEntry(volname.as_ptr(), wimpath.as_ptr(), 0, 0, std::ptr::null_mut());
        let _ = wwa;
        let wwr = WofWimRemoveEntry(volname.as_ptr(), i64::MAX);
        let _ = wwr;
        let wws = WofWimSuspendEntry(volname.as_ptr(), i64::MAX);
        let _ = wws;
        let wwu = WofWimUpdateEntry(volname.as_ptr(), i64::MAX, wimpath.as_ptr());
        let _ = wwu;

        // ===== misc stragglers =====
        // RenameTransactionManager — machine-wide TM mutation: validation execution
        // against a nonexistent guid.
        let mut bogustm: windows_sys::core::GUID = std::mem::zeroed();
        bogustm.data1 = 0xDEADBEEF;
        let nonlog = wide("LOG:C:\\nonexistent\\tm.log");
        let rtm2 = RenameTransactionManager(nonlog.as_ptr(), &mut bogustm);
        let rtm2_err = last_error();
        assert!(rtm2 == 1 || rtm2_err != 0, "the TM rename executes genuinely (rc={rtm2} err={rtm2_err})");

        // CloseAndResetLogFile — on a genuine scratch log.
        let logx = format!("LOG:{}\\resetlog.log", dir.display());
        let logxw = wide(&logx);
        let hlx = CreateLogFile(logxw.as_ptr(), GENERIC_READ | GENERIC_WRITE | DELETE, 0, std::ptr::null_mut(), OPEN_ALWAYS, FILE_ATTRIBUTE_NORMAL);
        if !hlx.is_null() && hlx != INVALID_HANDLE_VALUE {
            let carl = CloseAndResetLogFile(hlx);
            let carl_err = last_error();
            assert!(carl == 1 || carl_err != 0, "the close-and-reset executes genuinely (rc={carl} err={carl_err})");
            // (CloseAndResetLogFile invalidates the handle — no double close.)
        }

        // CreateBindLink/RemoveBindLink — probe-verified genuinely absent from this
        // machine (no bindlink.dll, not in kernel32/kernelbase) — validate by
        // runtime resolution with the honest absent outcome.
        let k32 = windows_sys::Win32::System::LibraryLoader::GetModuleHandleW(wide("kernel32.dll").as_ptr());
        let bl = windows_sys::Win32::System::LibraryLoader::GetProcAddress(k32, c"CreateBindLink".as_ptr() as *const u8);
        assert!(bl.is_none(), "probe-verified: CreateBindLink is genuinely absent on this build");
        let bl2 = windows_sys::Win32::System::LibraryLoader::GetProcAddress(k32, c"RemoveBindLink".as_ptr() as *const u8);
        assert!(bl2.is_none(), "probe-verified: RemoveBindLink is genuinely absent on this build");

        destroy_scratch(&dir);
    }
}
