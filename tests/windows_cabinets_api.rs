//! Create, inspect, extract, and truncate a real cabinet file.
//!
//! cabinet.dll uses the cdecl callback convention on 32-bit Windows, unlike
//! the stdcall system convention used by most Win32 callbacks. The small
//! binding surface below therefore uses `extern "C"` explicitly instead of
//! the metadata-generated callback aliases.

#![cfg(windows)]

use std::{
    ffi::{CStr, CString, c_void},
    fs,
    path::{Path, PathBuf},
    ptr,
    time::{SystemTime, UNIX_EPOCH},
};

use windows_sys::Win32::Foundation::{
    CloseHandle, GENERIC_READ, GENERIC_WRITE, HANDLE, INVALID_HANDLE_VALUE,
};
use windows_sys::Win32::Storage::Cabinets::{
    CCAB, ERF, FDICABINETINFO, FDIDECRYPT, FDINOTIFICATION, cpuUNKNOWN, fdintCLOSE_FILE_INFO,
    fdintCOPY_FILE, tcompTYPE_MSZIP,
};
use windows_sys::Win32::Storage::FileSystem::{
    CREATE_ALWAYS, CREATE_NEW, CreateFileA, DeleteFileA, FILE_ATTRIBUTE_NORMAL, FILE_CURRENT,
    FILE_SHARE_DELETE, FILE_SHARE_READ, FILE_SHARE_WRITE, OPEN_ALWAYS, OPEN_EXISTING, ReadFile,
    SetEndOfFile, SetFilePointerEx, TRUNCATE_EXISTING, WriteFile,
};
use windows_sys::Win32::System::Memory::{GetProcessHeap, HeapAlloc, HeapFree};

const O_RDONLY: i32 = 0;
const O_WRONLY: i32 = 1;
const O_RDWR: i32 = 2;
const O_CREAT: i32 = 0x0100;
const O_TRUNC: i32 = 0x0200;
const O_EXCL: i32 = 0x0400;
const O_BINARY: i32 = 0x8000;

type FnFilePlaced = unsafe extern "C" fn(*mut CCAB, *const u8, i32, i32, *mut c_void) -> i32;
type FnAlloc = unsafe extern "C" fn(u32) -> *mut c_void;
type FnFciFree = unsafe extern "C" fn(*mut c_void);
type FnFdiFree = unsafe extern "C" fn(*const c_void);
type FnFciOpen = unsafe extern "C" fn(*const u8, i32, i32, *mut i32, *mut c_void) -> isize;
type FnFciRead = unsafe extern "C" fn(isize, *mut c_void, u32, *mut i32, *mut c_void) -> u32;
type FnFciWrite = unsafe extern "C" fn(isize, *const c_void, u32, *mut i32, *mut c_void) -> u32;
type FnFciClose = unsafe extern "C" fn(isize, *mut i32, *mut c_void) -> i32;
type FnFciSeek = unsafe extern "C" fn(isize, i32, i32, *mut i32, *mut c_void) -> i32;
type FnFciDelete = unsafe extern "C" fn(*const u8, *mut i32, *mut c_void) -> i32;
type FnFciTempFile = unsafe extern "C" fn(*mut u8, i32, *mut c_void) -> i32;
type FnFciNextCabinet = unsafe extern "C" fn(*mut CCAB, u32, *mut c_void) -> i32;
type FnFciStatus = unsafe extern "C" fn(u32, u32, u32, *mut c_void) -> i32;
type FnFciOpenInfo =
    unsafe extern "C" fn(*const u8, *mut u16, *mut u16, *mut u16, *mut i32, *mut c_void) -> isize;

type FnOpen = unsafe extern "C" fn(*const u8, i32, i32) -> isize;
type FnRead = unsafe extern "C" fn(isize, *mut c_void, u32) -> u32;
type FnWrite = unsafe extern "C" fn(isize, *const c_void, u32) -> u32;
type FnClose = unsafe extern "C" fn(isize) -> i32;
type FnSeek = unsafe extern "C" fn(isize, i32, i32) -> i32;
type FnNotify = unsafe extern "C" fn(i32, *mut FDINOTIFICATION) -> isize;
type FnDecrypt = unsafe extern "C" fn(*mut FDIDECRYPT) -> i32;

#[link(name = "cabinet")]
unsafe extern "C" {
    fn FCICreate(
        perf: *mut ERF,
        pfnfcifp: Option<FnFilePlaced>,
        pfna: Option<FnAlloc>,
        pfnf: Option<FnFciFree>,
        pfnopen: Option<FnFciOpen>,
        pfnread: Option<FnFciRead>,
        pfnwrite: Option<FnFciWrite>,
        pfnclose: Option<FnFciClose>,
        pfnseek: Option<FnFciSeek>,
        pfndelete: Option<FnFciDelete>,
        pfnfcigtf: Option<FnFciTempFile>,
        pccab: *mut CCAB,
        pv: *mut c_void,
    ) -> *mut c_void;
    fn FCIAddFile(
        hfci: *const c_void,
        pszsourcefile: *const u8,
        pszfilename: *const u8,
        fexecute: i32,
        pfnfcignc: Option<FnFciNextCabinet>,
        pfnfcis: Option<FnFciStatus>,
        pfnfcigoi: Option<FnFciOpenInfo>,
        typecompress: u16,
    ) -> i32;
    fn FCIFlushCabinet(
        hfci: *const c_void,
        fgetnextcab: i32,
        pfnfcignc: Option<FnFciNextCabinet>,
        pfnfcis: Option<FnFciStatus>,
    ) -> i32;
    fn FCIFlushFolder(
        hfci: *const c_void,
        pfnfcignc: Option<FnFciNextCabinet>,
        pfnfcis: Option<FnFciStatus>,
    ) -> i32;
    fn FCIDestroy(hfci: *const c_void) -> i32;

    fn FDICreate(
        pfnalloc: Option<FnAlloc>,
        pfnfree: Option<FnFdiFree>,
        pfnopen: Option<FnOpen>,
        pfnread: Option<FnRead>,
        pfnwrite: Option<FnWrite>,
        pfnclose: Option<FnClose>,
        pfnseek: Option<FnSeek>,
        cputype: i32,
        perf: *mut ERF,
    ) -> *mut c_void;
    fn FDIDestroy(hfdi: *const c_void) -> i32;
    fn FDIIsCabinet(hfdi: *const c_void, hf: isize, pfdici: *mut FDICABINETINFO) -> i32;
    fn FDICopy(
        hfdi: *const c_void,
        pszcabinet: *const u8,
        pszcabpath: *const u8,
        flags: i32,
        pfnfdin: Option<FnNotify>,
        pfnfdid: Option<FnDecrypt>,
        pvuser: *mut c_void,
    ) -> i32;
    fn FDITruncateCabinet(
        hfdi: *const c_void,
        pszcabinetname: *const u8,
        ifoldertodelete: u16,
    ) -> i32;
}

struct CabinetState {
    temp_dir: Vec<u8>,
    extract_dir: Vec<u8>,
    temp_counter: u32,
    copied_files: u32,
}

struct TemporaryDirectory(PathBuf);

impl Drop for TemporaryDirectory {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.0);
    }
}

fn path_bytes(path: &Path) -> Vec<u8> {
    path.to_str()
        .expect("temporary path must be valid Unicode")
        .as_bytes()
        .to_vec()
}

fn nul_terminated(mut bytes: Vec<u8>) -> Vec<u8> {
    bytes.push(0);
    bytes
}

fn with_trailing_separator(mut bytes: Vec<u8>) -> Vec<u8> {
    if !bytes.last().is_some_and(|c| *c == b'\\' || *c == b'/') {
        bytes.push(b'\\');
    }
    bytes
}

fn write_fixed_string(field: &mut [i8; 256], bytes: &[u8]) {
    assert!(bytes.len() < field.len());
    field.fill(0);
    for (index, byte) in bytes.iter().copied().chain([0]).enumerate() {
        field[index] = byte as i8;
    }
}

unsafe fn set_callback_error(err: *mut i32) {
    unsafe {
        if !err.is_null() {
            *err = 1;
        }
    }
}

unsafe fn open_file_impl(path: *const u8, oflag: i32, _pmode: i32) -> isize {
    unsafe {
        let access = match oflag & 3 {
            O_WRONLY => GENERIC_WRITE,
            O_RDWR => GENERIC_READ | GENERIC_WRITE,
            _ => GENERIC_READ,
        };
        let creation = if oflag & O_CREAT != 0 && oflag & O_EXCL != 0 {
            CREATE_NEW
        } else if oflag & O_CREAT != 0 && oflag & O_TRUNC != 0 {
            CREATE_ALWAYS
        } else if oflag & O_CREAT != 0 {
            OPEN_ALWAYS
        } else if oflag & O_TRUNC != 0 {
            TRUNCATE_EXISTING
        } else {
            OPEN_EXISTING
        };
        let handle = CreateFileA(
            path,
            access,
            FILE_SHARE_READ | FILE_SHARE_WRITE | FILE_SHARE_DELETE,
            ptr::null(),
            creation,
            FILE_ATTRIBUTE_NORMAL,
            ptr::null_mut(),
        );
        if handle.is_null() || handle == INVALID_HANDLE_VALUE {
            -1
        } else {
            handle as isize
        }
    }
}

unsafe fn read_file_impl(hf: isize, memory: *mut c_void, cb: u32) -> Option<u32> {
    unsafe {
        let handle = hf as HANDLE;
        let mut done = 0u32;
        if ReadFile(handle, memory.cast(), cb, &mut done, ptr::null_mut()) == 0 {
            None
        } else {
            Some(done)
        }
    }
}

unsafe fn write_file_impl(hf: isize, memory: *const c_void, cb: u32) -> Option<u32> {
    unsafe {
        let handle = hf as HANDLE;
        if cb == 0 {
            let mut position = 0i64;
            if SetFilePointerEx(handle, 0, &mut position, FILE_CURRENT) == 0
                || SetEndOfFile(handle) == 0
            {
                return None;
            }
            return Some(0);
        }
        let mut done = 0u32;
        if WriteFile(handle, memory.cast(), cb, &mut done, ptr::null_mut()) == 0 {
            None
        } else {
            Some(done)
        }
    }
}

unsafe fn close_file_impl(hf: isize) -> i32 {
    unsafe {
        if hf == -1 || hf == 0 {
            return -1;
        }
        if CloseHandle(hf as HANDLE) == 0 {
            -1
        } else {
            0
        }
    }
}

unsafe fn seek_file_impl(hf: isize, dist: i32, seektype: i32) -> i32 {
    unsafe {
        let mut position = 0i64;
        if SetFilePointerEx(hf as HANDLE, dist as i64, &mut position, seektype as u32) == 0 {
            -1
        } else {
            position as i32
        }
    }
}

unsafe extern "C" fn cabinet_alloc(cb: u32) -> *mut c_void {
    unsafe { HeapAlloc(GetProcessHeap(), 0, cb as usize) }
}

unsafe extern "C" fn cabinet_fci_free(memory: *mut c_void) {
    unsafe {
        if !memory.is_null() {
            HeapFree(GetProcessHeap(), 0, memory);
        }
    }
}

unsafe extern "C" fn cabinet_fdi_free(memory: *const c_void) {
    unsafe {
        if !memory.is_null() {
            HeapFree(GetProcessHeap(), 0, memory);
        }
    }
}

unsafe extern "C" fn fci_file_placed(
    _pccab: *mut CCAB,
    _pszfile: *const u8,
    _cbfile: i32,
    _fcontinuation: i32,
    _pv: *mut c_void,
) -> i32 {
    0
}

unsafe extern "C" fn fci_open(
    path: *const u8,
    oflag: i32,
    pmode: i32,
    err: *mut i32,
    _pv: *mut c_void,
) -> isize {
    unsafe {
        let handle = open_file_impl(path, oflag, pmode);
        if handle == -1 {
            set_callback_error(err);
        }
        handle
    }
}

unsafe extern "C" fn fci_read(
    hf: isize,
    memory: *mut c_void,
    cb: u32,
    err: *mut i32,
    _pv: *mut c_void,
) -> u32 {
    unsafe {
        match read_file_impl(hf, memory, cb) {
            Some(read) => read,
            None => {
                set_callback_error(err);
                u32::MAX
            }
        }
    }
}

unsafe extern "C" fn fci_write(
    hf: isize,
    memory: *const c_void,
    cb: u32,
    err: *mut i32,
    _pv: *mut c_void,
) -> u32 {
    unsafe {
        match write_file_impl(hf, memory, cb) {
            Some(written) => written,
            None => {
                set_callback_error(err);
                u32::MAX
            }
        }
    }
}

unsafe extern "C" fn fci_close(hf: isize, err: *mut i32, _pv: *mut c_void) -> i32 {
    unsafe {
        let result = close_file_impl(hf);
        if result != 0 {
            set_callback_error(err);
        }
        result
    }
}

unsafe extern "C" fn fci_seek(
    hf: isize,
    dist: i32,
    seektype: i32,
    err: *mut i32,
    _pv: *mut c_void,
) -> i32 {
    unsafe {
        let result = seek_file_impl(hf, dist, seektype);
        if result == -1 {
            set_callback_error(err);
        }
        result
    }
}

unsafe extern "C" fn fci_delete(path: *const u8, err: *mut i32, _pv: *mut c_void) -> i32 {
    unsafe {
        if DeleteFileA(path) == 0 {
            set_callback_error(err);
            -1
        } else {
            0
        }
    }
}

unsafe extern "C" fn fci_temp_file(psztempname: *mut u8, cbtempname: i32, pv: *mut c_void) -> i32 {
    unsafe {
        if psztempname.is_null() || pv.is_null() {
            return 0;
        }
        let state = &mut *(pv as *mut CabinetState);
        state.temp_counter = state.temp_counter.wrapping_add(1);
        let mut path = state.temp_dir.clone();
        path.extend_from_slice(format!("\\cabtmp{:03}.tmp", state.temp_counter).as_bytes());
        if path.len() + 1 > cbtempname as usize {
            return 0;
        }
        ptr::copy_nonoverlapping(path.as_ptr(), psztempname, path.len());
        *psztempname.add(path.len()) = 0;
        1
    }
}

unsafe extern "C" fn fci_next_cabinet(_pccab: *mut CCAB, _cbprevcab: u32, _pv: *mut c_void) -> i32 {
    1
}

unsafe extern "C" fn fci_status(_typestatus: u32, _cb1: u32, _cb2: u32, _pv: *mut c_void) -> i32 {
    0
}

unsafe extern "C" fn fci_open_info(
    pszname: *const u8,
    pdate: *mut u16,
    ptime: *mut u16,
    pattribs: *mut u16,
    err: *mut i32,
    pv: *mut c_void,
) -> isize {
    unsafe {
        let handle = fci_open(pszname, O_RDONLY | O_BINARY, 0, err, pv);
        if handle != -1 {
            if !pdate.is_null() {
                *pdate = (1 << 5) | 1;
            }
            if !ptime.is_null() {
                *ptime = 0;
            }
            if !pattribs.is_null() {
                *pattribs = 0x20;
            }
        }
        handle
    }
}

unsafe extern "C" fn fdi_open(path: *const u8, oflag: i32, pmode: i32) -> isize {
    unsafe { open_file_impl(path, oflag, pmode) }
}

unsafe extern "C" fn fdi_read(hf: isize, memory: *mut c_void, cb: u32) -> u32 {
    unsafe { read_file_impl(hf, memory, cb).unwrap_or(u32::MAX) }
}

unsafe extern "C" fn fdi_write(hf: isize, memory: *const c_void, cb: u32) -> u32 {
    unsafe { write_file_impl(hf, memory, cb).unwrap_or(u32::MAX) }
}

unsafe extern "C" fn fdi_close(hf: isize) -> i32 {
    unsafe { close_file_impl(hf) }
}

unsafe extern "C" fn fdi_seek(hf: isize, dist: i32, seektype: i32) -> i32 {
    unsafe { seek_file_impl(hf, dist, seektype) }
}

fn sanitized_leaf_name(name: &[u8]) -> Option<&[u8]> {
    let start = name
        .iter()
        .rposition(|c| *c == b'\\' || *c == b'/')
        .map_or(0, |index| index + 1);
    let leaf = &name[start..];
    if leaf.is_empty()
        || leaf == b"."
        || leaf == b".."
        || leaf.windows(2).any(|w| w == b"..")
        || leaf.contains(&b':')
    {
        None
    } else {
        Some(leaf)
    }
}

unsafe extern "C" fn fdi_notify(fdint: i32, pfdin: *mut FDINOTIFICATION) -> isize {
    unsafe {
        if pfdin.is_null() {
            return -1;
        }
        let notification = &mut *pfdin;
        if fdint == fdintCOPY_FILE {
            if notification.pv.is_null() || notification.psz1.is_null() {
                return -1;
            }
            let state = &mut *(notification.pv as *mut CabinetState);
            let cabinet_name = CStr::from_ptr(notification.psz1.cast()).to_bytes();
            let Some(leaf) = sanitized_leaf_name(cabinet_name) else {
                return -1;
            };
            let mut output = state.extract_dir.clone();
            output.push(b'\\');
            output.extend_from_slice(leaf);
            output.push(0);
            return open_file_impl(output.as_ptr(), O_WRONLY | O_CREAT | O_TRUNC | O_BINARY, 0);
        }
        if fdint == fdintCLOSE_FILE_INFO {
            let result = close_file_impl(notification.hf);
            if result == 0 {
                if !notification.pv.is_null() {
                    let state = &mut *(notification.pv as *mut CabinetState);
                    state.copied_files = state.copied_files.wrapping_add(1);
                }
                return 1;
            }
            return -1;
        }
        0
    }
}

#[test]
fn fci_fdi_create_copy_and_truncate_roundtrip() {
    let unique = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .expect("system time")
        .as_nanos();
    let root =
        std::env::temp_dir().join(format!("kikizake-cabinets-{}-{unique}", std::process::id()));
    fs::create_dir(&root).expect("create cabinet test directory");
    let _cleanup = TemporaryDirectory(root.clone());
    let extract = root.join("extract");
    fs::create_dir(&extract).expect("create extraction directory");

    let one_path = root.join("one.txt");
    let two_path = root.join("two.bin");
    let one_bytes = b"alpha-content-alpha-content-alpha-content".repeat(8);
    let two_bytes: Vec<u8> = (0..=255u8).cycle().take(768).collect();
    fs::write(&one_path, &one_bytes).expect("write first source file");
    fs::write(&two_path, &two_bytes).expect("write second source file");

    let root_bytes = path_bytes(&root);
    let root_slash = with_trailing_separator(root_bytes.clone());
    let extract_bytes = path_bytes(&extract);
    let mut state = CabinetState {
        temp_dir: root_bytes,
        extract_dir: extract_bytes,
        temp_counter: 0,
        copied_files: 0,
    };

    let mut ccab = CCAB::default();
    ccab.cb = 0x7fff_ffff;
    ccab.cbFolderThresh = 0x1_0000;
    ccab.setID = 0x5a71;
    write_fixed_string(&mut ccab.szDisk, b"disk1");
    write_fixed_string(&mut ccab.szCab, b"kikizake.cab");
    write_fixed_string(&mut ccab.szCabPath, &root_slash);

    let one_source = CString::new(path_bytes(&one_path)).expect("first source path");
    let two_source = CString::new(path_bytes(&two_path)).expect("second source path");
    let cabinet_name = b"kikizake.cab\0";
    let cabinet_dir = nul_terminated(root_slash.clone());
    let state_ptr = &raw mut state as *mut c_void;

    unsafe {
        let mut erf = ERF::default();
        let hfci = FCICreate(
            &mut erf,
            Some(fci_file_placed),
            Some(cabinet_alloc),
            Some(cabinet_fci_free),
            Some(fci_open),
            Some(fci_read),
            Some(fci_write),
            Some(fci_close),
            Some(fci_seek),
            Some(fci_delete),
            Some(fci_temp_file),
            &mut ccab,
            state_ptr,
        );
        assert!(
            !hfci.is_null(),
            "FCICreate failed: oper={} type={} error={}",
            erf.erfOper,
            erf.erfType,
            erf.fError
        );
        assert_ne!(
            FCIAddFile(
                hfci,
                one_source.as_ptr().cast(),
                b"one.txt\0".as_ptr(),
                0,
                Some(fci_next_cabinet),
                Some(fci_status),
                Some(fci_open_info),
                tcompTYPE_MSZIP as u16,
            ),
            0,
            "FCIAddFile one.txt failed: oper={} type={} error={}",
            erf.erfOper,
            erf.erfType,
            erf.fError
        );
        assert_ne!(
            FCIFlushFolder(hfci, Some(fci_next_cabinet), Some(fci_status)),
            0
        );
        assert_ne!(
            FCIAddFile(
                hfci,
                two_source.as_ptr().cast(),
                b"two.bin\0".as_ptr(),
                0,
                Some(fci_next_cabinet),
                Some(fci_status),
                Some(fci_open_info),
                tcompTYPE_MSZIP as u16,
            ),
            0,
            "FCIAddFile two.bin failed: oper={} type={} error={}",
            erf.erfOper,
            erf.erfType,
            erf.fError
        );
        assert_ne!(
            FCIFlushCabinet(hfci, 0, Some(fci_next_cabinet), Some(fci_status)),
            0
        );
        assert_ne!(FCIDestroy(hfci), 0);

        let cabinet_path = root.join("kikizake.cab");
        let cabinet_len = fs::metadata(&cabinet_path).expect("created cabinet").len();
        assert!(cabinet_len > 0);

        let mut erf_fdi = ERF::default();
        let hfdi = FDICreate(
            Some(cabinet_alloc),
            Some(cabinet_fdi_free),
            Some(fdi_open),
            Some(fdi_read),
            Some(fdi_write),
            Some(fdi_close),
            Some(fdi_seek),
            cpuUNKNOWN,
            &mut erf_fdi,
        );
        assert!(
            !hfdi.is_null(),
            "FDICreate failed: oper={} type={} error={}",
            erf_fdi.erfOper,
            erf_fdi.erfType,
            erf_fdi.fError
        );

        let cabinet_full = CString::new(path_bytes(&cabinet_path)).expect("cabinet path");
        let cabinet_file = open_file_impl(cabinet_full.as_ptr().cast(), O_RDONLY | O_BINARY, 0);
        assert_ne!(cabinet_file, -1);
        let mut info = FDICABINETINFO::default();
        assert_ne!(FDIIsCabinet(hfdi, cabinet_file, &mut info), 0);
        assert_eq!(close_file_impl(cabinet_file), 0);
        assert_eq!(info.cFiles, 2);
        assert_eq!(info.cFolders, 2);
        assert_eq!(info.setID, 0x5a71);

        assert_ne!(
            FDICopy(
                hfdi,
                cabinet_name.as_ptr(),
                cabinet_dir.as_ptr(),
                0,
                Some(fdi_notify),
                None,
                state_ptr,
            ),
            0,
            "FDICopy failed: oper={} type={} error={}",
            erf_fdi.erfOper,
            erf_fdi.erfType,
            erf_fdi.fError
        );
        assert_eq!(state.copied_files, 2);
        assert_eq!(
            fs::read(extract.join("one.txt")).expect("extracted one.txt"),
            one_bytes
        );
        assert_eq!(
            fs::read(extract.join("two.bin")).expect("extracted two.bin"),
            two_bytes
        );

        let truncated_path = root.join("truncated.cab");
        fs::copy(&cabinet_path, &truncated_path).expect("copy cabinet before truncation");
        let truncated = CString::new(path_bytes(&truncated_path)).expect("truncated cabinet path");
        assert_ne!(FDITruncateCabinet(hfdi, truncated.as_ptr().cast(), 1), 0);
        let truncated_file = open_file_impl(truncated.as_ptr().cast(), O_RDONLY | O_BINARY, 0);
        assert_ne!(truncated_file, -1);
        let mut truncated_info = FDICABINETINFO::default();
        assert_ne!(FDIIsCabinet(hfdi, truncated_file, &mut truncated_info), 0);
        assert_eq!(close_file_impl(truncated_file), 0);
        assert_eq!(truncated_info.cFolders, 1);
        assert!(truncated_info.cbCabinet < info.cbCabinet);
        assert_ne!(FDIDestroy(hfdi), 0);
    }
}
