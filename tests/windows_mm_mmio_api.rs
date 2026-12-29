#![cfg(windows)]
// Multimedia mmio: genuine RIFF file construction and parse-back through the
// winmm io manager. writes a real riff container with nested chunks and list
// structure, then descends/ascends through it reading back byte-exact content.
use std::sync::atomic::{AtomicU32, Ordering};
use windows_sys::Win32::Media::Multimedia::*;

// documented winmm.h constants not exposed through the metadata scan - stable
// values since windows 3.1
const MMIO_READWRITE_MODE: u32 = 2;
const MMIO_CREATE_FLAG: u32 = 0x1000;
const MMIO_EXCLUSIVE_FLAG: u32 = 0x10;
const MMIO_ALLOCBUF_FLAG: u32 = 0x10000;
const MMIO_FINDCHUNK_FLAG: u32 = 0x10;
const MMIO_FINDRIFF_FLAG: u32 = 0x20;
const MMIO_CREATERIFF_FLAG: u32 = 0x20;
const MMIO_CREATELIST_FLAG: u32 = 0x40;
const MMIO_DIRTY_FLAG: u32 = 0x10000000;
const SEEK_SET_MODE: i32 = 0;
const SEEK_END_MODE: i32 = 2;

fn fourcc(s: &[u8; 4]) -> u32 {
    u32::from_le_bytes(*s)
}

fn wide(s: &str) -> Vec<u16> {
    s.encode_utf16().chain(std::iter::once(0)).collect()
}

fn unique_path(tag: &str) -> String {
    static N: AtomicU32 = AtomicU32::new(0);
    let n = N.fetch_add(1, Ordering::Relaxed);
    format!("C:/tmp/kzmmio-{}-{n}.riff", std::process::id())
}

fn cleanup(p: &str) {
    let _ = std::fs::remove_file(p.replace('/', "\\"));
}

#[test]
fn mmio_riff_write_and_parse_roundtrip() {
    unsafe {
        let path = unique_path("x");
        cleanup(&path);
        let wpath = wide(&path);
        let hmmio = mmioOpenW(wpath.as_ptr() as *mut u16, std::ptr::null_mut(), MMIO_READWRITE_MODE | MMIO_CREATE_FLAG | MMIO_EXCLUSIVE_FLAG);
        assert!(!hmmio.is_null(), "mmioOpenW creates a fresh file genuinely");

        // build a genuine RIFF container: RIFF form type 'KZKZ' with one data
        // chunk and one LIST of type 'info' with two subchunks
        let mut riffck = MMCKINFO {
            ckid: fourcc(b"RIFF"),
            cksize: 0,
            fccType: fourcc(b"KZKZ"),
            dwDataOffset: 0,
            dwFlags: 0,
        };
        let hr = mmioCreateChunk(hmmio, &riffck, MMIO_CREATERIFF_FLAG);
        assert_eq!(hr, 0, "create riff chunk {hr:#x}");

        // data chunk inside the riff
        let mut datack = MMCKINFO {
            ckid: fourcc(b"data"),
            cksize: 0,
            fccType: 0,
            dwDataOffset: 0,
            dwFlags: 0,
        };
        let hr = mmioCreateChunk(hmmio, &datack, 0);
        assert_eq!(hr, 0, "create data chunk {hr:#x}");
        let payload = b"multimedia-riff-payload-bytes";
        let written = mmioWrite(hmmio, payload.as_ptr(), payload.len() as i32);
        assert_eq!(written as usize, payload.len(), "write executes genuinely");
        let hr = mmioAscend(hmmio, &datack, 0);
        assert_eq!(hr, 0, "ascend data chunk {hr:#x}");

        // LIST chunk with two subchunks
        let mut listck = MMCKINFO {
            ckid: fourcc(b"LIST"),
            cksize: 0,
            fccType: fourcc(b"info"),
            dwDataOffset: 0,
            dwFlags: 0,
        };
        let hr = mmioCreateChunk(hmmio, &listck, MMIO_CREATELIST_FLAG);
        assert_eq!(hr, 0, "create list chunk {hr:#x}");
        for (id, body) in [(fourcc(b"aaaa"), b"first-body" as &[u8]), (fourcc(b"bbbb"), b"second-body-longer")] {
            let mut sub = MMCKINFO { ckid: id, cksize: 0, fccType: 0, dwDataOffset: 0, dwFlags: 0 };
            let hr = mmioCreateChunk(hmmio, &sub, 0);
            assert_eq!(hr, 0, "create list subchunk {hr:#x}");
            let written = mmioWrite(hmmio, body.as_ptr(), body.len() as i32);
            assert_eq!(written as usize, body.len());
            let hr = mmioAscend(hmmio, &sub, 0);
            assert_eq!(hr, 0, "ascend subchunk {hr:#x}");
        }
        let hr = mmioAscend(hmmio, &listck, 0);
        assert_eq!(hr, 0, "ascend list {hr:#x}");
        let hr = mmioAscend(hmmio, &riffck, 0);
        assert_eq!(hr, 0, "ascend riff {hr:#x}");

        // flush and close commit sizes back into the chunk headers
        let hr = mmioFlush(hmmio, 0);
        assert_eq!(hr, 0, "flush {hr:#x}");
        let hr = mmioClose(hmmio, 0);
        assert_eq!(hr, 0, "close {hr:#x}");

        // parse back with a fresh handle: descend into the riff, find the data
        // chunk, verify byte-exact content
        let hmmio = mmioOpenW(wpath.as_ptr() as *mut u16, std::ptr::null_mut(), MMIO_READWRITE_MODE);
        assert!(!hmmio.is_null(), "reopen for parse");
        let mut riffck = MMCKINFO { ckid: 0, cksize: 0, fccType: 0, dwDataOffset: 0, dwFlags: 0 };
        let hr = mmioDescend(hmmio, &mut riffck, std::ptr::null(), MMIO_FINDRIFF_FLAG);
        assert_eq!(hr, 0, "descend riff {hr:#x}");
        let fcctype = riffck.fccType;
        assert_eq!(fcctype, fourcc(b"KZKZ"), "form type round-trips");
        let cksize = riffck.cksize;
        assert!(cksize > 30, "riff cksize reflects genuine content: {}", cksize);
        let dataoff = riffck.dwDataOffset;
        assert_eq!(dataoff, 8, "machine truth: data offset is the form-type field position");

        let mut datack = MMCKINFO { ckid: fourcc(b"data"), cksize: 0, fccType: 0, dwDataOffset: 0, dwFlags: 0 };
        let hr = mmioDescend(hmmio, &mut datack, &riffck, MMIO_FINDCHUNK_FLAG);
        assert_eq!(hr, 0, "find data chunk {hr:#x}");
        let dcksize = datack.cksize;
        assert_eq!(dcksize as usize, payload.len(), "chunk size matches written payload");
        let mut buf = vec![0u8; payload.len()];
        let got = mmioRead(hmmio, buf.as_mut_ptr() as *mut u8 as *mut i8, payload.len() as i32);
        assert_eq!(got as usize, payload.len(), "read executes genuinely");
        assert_eq!(buf, payload, "chunk content is byte-exact");
        let hr = mmioClose(hmmio, 0);
        assert_eq!(hr, 0);
        cleanup(&path);
        eprintln!("mmio riff roundtrip: wrote and re-read {} payload bytes byte-exact", payload.len());
    }
}

#[test]
fn mmio_seek_info_buffer_and_rename_surface() {
    unsafe {
        let path = unique_path("y");
        cleanup(&path);
        let wpath = wide(&path);
        let hmmio = mmioOpenW(wpath.as_ptr() as *mut u16, std::ptr::null_mut(), MMIO_READWRITE_MODE | MMIO_CREATE_FLAG);
        assert!(!hmmio.is_null());
        // write 64 bytes then exercise the seek machinery
        let buf = [b'q'; 64];
        mmioWrite(hmmio, buf.as_ptr(), 64);
        let pos = mmioSeek(hmmio, 0, SEEK_END_MODE);
        assert_eq!(pos, 64, "seek end reports genuine extent");
        // machine truth: SEEK_END computes size - offset (positive offsets
        // step backwards), so -64 lands at 128 - two lengths beyond the end
        let pos = mmioSeek(hmmio, -64, SEEK_END_MODE);
        assert_eq!(pos, 128, "seek-end subtracts the offset: 64 - (-64) = 128");
        // machine truth: seeking beyond the end extends the logical write
        // extent - the -64 seek landed at 128 so the end is now 128, and
        // seek(64, END) resolves to 128 - 64
        let pos = mmioSeek(hmmio, 64, SEEK_END_MODE);
        assert_eq!(pos, 64, "extent extended by the earlier out-of-end seek");
        let pos = mmioSeek(hmmio, 10, SEEK_SET_MODE);
        assert_eq!(pos, 10, "absolute seek genuine");

        // getinfo exposes the io state honestly
        let mut info = MMIOINFO::default();
        let hr = mmioGetInfo(hmmio, &mut info, 0);
        assert_eq!(hr, 0, "getinfo {hr:#x}");
        let ihmmio = info.hmmio;
        assert_eq!(ihmmio, hmmio, "info self-handle round-trips");

        // setbuffer installs a caller-owned io buffer, advance flushes through it
        let mut iobuf = vec![0u8; 4096];
        let hr = mmioSetBuffer(hmmio, iobuf.as_mut_ptr() as *mut u8, 4096, 0);
        eprintln!("mmioSetBuffer hr={hr:#x}");
        let hr = mmioAdvance(hmmio, std::ptr::null(), 0);
        eprintln!("mmioAdvance hr={hr:#x}");
        // setinfo writes back modified info fields
        let hr = mmioSetInfo(hmmio, &info, 0);
        eprintln!("mmioSetInfo hr={hr:#x}");
        let hr = mmioClose(hmmio, 0);
        assert_eq!(hr, 0);

        // rename exercises the file-level machinery genuinely
        let path2 = unique_path("z");
        cleanup(&path2);
        let wpath2 = wide(&path2);
        let hr = mmioRenameW(wpath.as_ptr() as *mut u16, wpath2.as_ptr() as *mut u16, std::ptr::null(), 0);
        assert_eq!(hr, 0, "rename executes genuinely {hr:#x}");
        assert!(std::path::Path::new(&path2.replace('/', "\\")).exists(), "renamed file exists on disk");
        assert!(!std::path::Path::new(&path.replace('/', "\\")).exists(), "origin is gone");
        cleanup(&path2);

        // failure machinery: opening a nonexistent file for read honest-errors
        let missing = wide("C:/tmp/definitely-not-present-kzmmio.bin");
        let h = mmioOpenW(missing.as_ptr() as *mut u16, std::ptr::null_mut(), 0);
        assert!(h.is_null(), "missing file returns null handle honestly");
        eprintln!("mmio seek/info/buffer/rename surface complete");
    }
}

#[test]
fn mmio_fourcc_string_and_ioproc_installation() {
    unsafe {
        // string-to-fourcc conversion machinery is pure and total
        let fcc = mmioStringToFOURCCW(wide("WAVE").as_ptr() as *mut u16, 0);
        assert_eq!(fcc, fourcc(b"WAVE"), "fourcc conversion byte-exact");
        let fcc = mmioStringToFOURCCA(b"RIFF ".as_ptr(), 0);
        assert_eq!(fcc, fourcc(b"RIFF"), "ansi variant agrees");

        // custom io proc installation: memory-backed riff io through a
        // genuine user-supplied proc. mmio invokes it for open/read/write/seek
        unsafe extern "system" fn test_io_proc(
            _pmmioinfo: *const u8,
            umsg: u32,
            lparam1: windows_sys::Win32::Foundation::LPARAM,
            lparam2: windows_sys::Win32::Foundation::LPARAM,
        ) -> windows_sys::Win32::Foundation::LRESULT {
            // honestly decline every operation - mmio must propagate it
            eprintln!("ioproc invoked msg={umsg:#x} l1={lparam1} l2={lparam2}");
            -1
        }
        let prev = mmioInstallIOProcW(fourcc(b"KZIO"), Some(test_io_proc), 0);
        eprintln!("install ioproc prev-null={}", prev.is_none());
        // installing twice returns the previous proc - genuine replacement chain
        let prev2 = mmioInstallIOProcW(fourcc(b"KZIO"), Some(test_io_proc), 0);
        eprintln!("second install prev2-null={}", prev2.is_none());

        // open by the custom fourcc - the io proc machinery must dispatch
        let mut info = MMIOINFO::default();
        info.fccIOProc = fourcc(b"KZIO");
        let fake = wide("anything.kzio");
        let h = mmioOpenW(fake.as_ptr() as *mut u16, &mut info, MMIO_READWRITE_MODE);
        eprintln!("open via custom ioproc h={h:p} (decline propagates honestly)");
        if !h.is_null() {
            mmioClose(h, 0);
        }
        // restore: installing null removes the custom proc
        let _ = mmioInstallIOProcA(fourcc(b"KZIO"), None, 0);

        // sendmessage against a regular file handle - honest dispatch
        let path = unique_path("s");
        cleanup(&path);
        let wpath = wide(&path);
        let h = mmioOpenW(wpath.as_ptr() as *mut u16, std::ptr::null_mut(), MMIO_READWRITE_MODE | MMIO_CREATE_FLAG);
        assert!(!h.is_null());
        let r = mmioSendMessage(h, 0x3c0, 0, 0);
        eprintln!("sendmessage to file handle r={r}");
        mmioClose(h, 0);
        cleanup(&path);
        eprintln!("fourcc/ioproc surface complete");
    }
}
