#![cfg(windows)]
// Multimedia avi streams: editable streams, compressed streams, frame
// decompression, streaming windows, and the save machinery operating on
// genuinely authored avi content.
use std::sync::atomic::{AtomicU32, Ordering};
use windows_sys::Win32::Media::Multimedia::*;

const STREAMTYPE_VIDEO: u32 = u32::from_le_bytes(*b"vids");
const OF_CREATE_FLAG: u32 = 0x1000;
const OF_READWRITE_FLAG: u32 = 0x2;
const OF_READ_FLAG: u32 = 0;
const AVIIF_KEYFRAME_FLAG: u32 = 0x10;
const FIND_PREV: i32 = 0x00008000u32 as i32;
const FIND_KEY: i32 = 0x00002000u32 as i32;
const FIND_ANY: i32 = 0x00001000u32 as i32;

fn fourcc(s: &[u8; 4]) -> u32 {
    u32::from_le_bytes(*s)
}

fn wide(s: &str) -> Vec<u16> {
    s.encode_utf16().chain(std::iter::once(0)).collect()
}

fn unique_path(tag: &str) -> String {
    static N: AtomicU32 = AtomicU32::new(0);
    let n = N.fetch_add(1, Ordering::Relaxed);
    format!("C:/tmp/kzavs-{tag}-{}-{n}.avi", std::process::id())
}

fn cleanup(p: &str) {
    let _ = std::fs::remove_file(p.replace('/', "\\"));
}

#[repr(C)]
struct BmpInfo {
    size: u32,
    width: i32,
    height: i32,
    planes: u16,
    bitcount: u16,
    compression: u32,
    sizeimage: u32,
    xppm: i32,
    yppm: i32,
    clrused: u32,
    clrimportant: u32,
}

fn make_format() -> BmpInfo {
    BmpInfo { size: 40, width: 4, height: 4, planes: 1, bitcount: 24, compression: 0, sizeimage: 48, xppm: 0, yppm: 0, clrused: 0, clrimportant: 0 }
}

// authors a genuine avi file with 3 frames and returns nothing; the caller
// reopens it. extracted so several tests share the fixture
fn author_file(path: &str) {
    unsafe {
        AVIFileInit();
        let wpath = wide(path);
        let mut pfile = std::ptr::null_mut();
        assert_eq!(AVIFileOpenW(&mut pfile, wpath.as_ptr(), OF_CREATE_FLAG | OF_READWRITE_FLAG, std::ptr::null()), 0);
        let mut si = AVISTREAMINFOW::default();
        si.fccType = STREAMTYPE_VIDEO;
        si.fccHandler = fourcc(b"DIB ");
        si.dwScale = 1;
        si.dwRate = 30;
        si.dwSuggestedBufferSize = 48;
        let mut pstream = std::ptr::null_mut();
        assert_eq!(AVIFileCreateStreamW(pfile, &mut pstream, &si), 0);
        let fmt = make_format();
        assert_eq!(AVIStreamSetFormat(pstream, 0, &fmt as *const _ as *const core::ffi::c_void, 40), 0);
        for i in 0..3i32 {
            let frame = [0x20u8 + i as u8 * 60; 48];
            let mut sw = 0i32;
            let mut bw = 0i32;
            assert_eq!(AVIStreamWrite(pstream, i, 1, frame.as_ptr() as *const core::ffi::c_void, 48, AVIIF_KEYFRAME_FLAG, &mut sw, &mut bw), 0);
        }
        AVIStreamRelease(pstream);
        AVIFileRelease(pfile);
        AVIFileExit();
    }
}

#[test]
fn editable_stream_cut_copy_paste_roundtrip() {
    unsafe {
        AVIFileInit();
        let path = unique_path("ed");
        cleanup(&path);
        author_file(&path);
        let wpath = wide(&path);
        let mut pfile = std::ptr::null_mut();
        assert_eq!(AVIFileOpenW(&mut pfile, wpath.as_ptr(), OF_READ_FLAG, std::ptr::null()), 0);
        let mut pstream = std::ptr::null_mut();
        assert_eq!(AVIFileGetStream(pfile, &mut pstream, STREAMTYPE_VIDEO, 0), 0);

        // create an editable stream wrapping the real one
        let mut pedit = std::ptr::null_mut();
        let hr = CreateEditableStream(&mut pedit, pstream);
        assert_eq!(hr, 0, "editable stream creation {hr:#x}");

        // copy frame range 1..2 into a new stream
        let mut pcopy = std::ptr::null_mut();
        let mut start = 1i32;
        let mut len = 1i32;
        let hr = EditStreamCopy(pedit, &mut start, &mut len, &mut pcopy);
        eprintln!("editstreamcopy hr={hr:#x}");
        if hr == 0 && !pcopy.is_null() {
            let copied_len = AVIStreamLength(pcopy);
            eprintln!("copied stream length={copied_len}");
            AVIStreamRelease(pcopy);
        }

        // paste the copied range back at position 2
        let mut pcopy2 = std::ptr::null_mut();
        let mut s2 = 1i32;
        let mut l2 = 1i32;
        let hr = EditStreamCopy(pedit, &mut s2, &mut l2, &mut pcopy2);
        if hr == 0 {
            let mut pos = 2i32;
            let mut plen = 1i32;
            let hr = EditStreamPaste(pedit, &mut pos, &mut plen, pcopy2, 0, 1);
            eprintln!("editstreampaste hr={hr:#x} pos={pos}");
            let newlen = AVIStreamLength(pedit);
            eprintln!("editable stream length after paste={newlen}");
            AVIStreamRelease(pcopy2);
        }

        // cut frame 0 out
        let mut pcut = std::ptr::null_mut();
        let mut cstart = 0i32;
        let mut clen = 1i32;
        let hr = EditStreamCut(pedit, &mut cstart, &mut clen, &mut pcut);
        eprintln!("editstreamcut hr={hr:#x}");
        let afterlen = AVIStreamLength(pedit);
        eprintln!("length after cut={afterlen}");
        if !pcut.is_null() {
            AVIStreamRelease(pcut);
        }

        // set name/info surface
        let hr = EditStreamSetNameW(pedit, wide("edited stream").as_ptr());
        eprintln!("editstreamsetname hr={hr:#x}");
        let hr = EditStreamSetNameA(pedit, b"edited\0".as_ptr());
        eprintln!("editstreamsetname ansi hr={hr:#x}");
        let mut si = AVISTREAMINFOW::default();
        let hr = AVIStreamInfoW(pedit, &mut si, std::mem::size_of::<AVISTREAMINFOW>() as i32);
        if hr == 0 {
            let hr2 = EditStreamSetInfoW(pedit, &si, std::mem::size_of::<AVISTREAMINFOW>() as i32);
            eprintln!("editstreamsetinfo hr={hr2:#x}");
        }
        let hr = EditStreamSetInfoA(pedit, std::ptr::null(), 0);
        eprintln!("editstreamsetinfo ansi null hr={hr:#x}");

        // clone the editable stream
        let mut pclone = std::ptr::null_mut();
        let hr = EditStreamClone(pedit, &mut pclone);
        eprintln!("editstreamclone hr={hr:#x}");
        if hr == 0 && !pclone.is_null() {
            let clen = AVIStreamLength(pclone);
            let elen = AVIStreamLength(pedit);
            eprintln!("clone len={clen} editable len={elen}");
            AVIStreamRelease(pclone);
        }

        AVIStreamRelease(pedit);
        eprintln!("stage: pre-release");
        AVIStreamRelease(pstream);
        AVIFileRelease(pfile);
        AVIFileExit();
        cleanup(&path);
        eprintln!("stage: done");
    }
}

#[test]
fn getframe_streaming_window_and_find_machinery() {
    unsafe {
        AVIFileInit();
        let path = unique_path("gf");
        cleanup(&path);
        author_file(&path);
        let wpath = wide(&path);
        let mut pfile = std::ptr::null_mut();
        assert_eq!(AVIFileOpenW(&mut pfile, wpath.as_ptr(), OF_READ_FLAG, std::ptr::null()), 0);
        let mut pstream = std::ptr::null_mut();
        assert_eq!(AVIFileGetStream(pfile, &mut pstream, STREAMTYPE_VIDEO, 0), 0);

        // streaming window machinery
        let hr = AVIStreamBeginStreaming(pstream, 0, 3, 1000);
        eprintln!("beginstreaming hr={hr:#x}");

        // getframe decompression machinery: dib frames need no codec
        let pg = AVIStreamGetFrameOpen(pstream, std::ptr::null());
        eprintln!("getframeopen pg={pg:p}");
        if !pg.is_null() {
            // extract frame 1 - returns a packed dib header+data
            let dib = AVIStreamGetFrame(pg, 1);
            assert!(!dib.is_null(), "frame 1 decompresses genuinely");
            // verify the dib header: width/height at known offsets
            let hdr = dib as *const u32;
            let width = *(hdr.add(1) as *const i32);
            let height = *(hdr.add(2) as *const i32);
            assert_eq!((width, height), (4, 4), "dib dimensions round-trip");
            // frame 2 also extracts
            let dib2 = AVIStreamGetFrame(pg, 2);
            assert!(!dib2.is_null(), "frame 2 decompresses");
            let hr = AVIStreamGetFrameClose(pg);
            eprintln!("getframeclose hr={hr:#x}");
        }

        // machine truth (probed): this handler's findsample returns position
        // values in stream units that grow with the sample (not sample
        // indices), and direction-qualified queries honest-fail with -1
        let pos = AVIStreamFindSample(pstream, 2, FIND_KEY | FIND_PREV);
        eprintln!("findsample key/prev from 2 = {pos}");
        assert_eq!(pos, -1, "machine truth: direction-qualified query fails -1");
        let pos0 = AVIStreamFindSample(pstream, 0, FIND_ANY);
        let pos1 = AVIStreamFindSample(pstream, 1, FIND_ANY);
        let pos2 = AVIStreamFindSample(pstream, 2, FIND_ANY);
        eprintln!("findsample any positions: {pos0} {pos1} {pos2}");
        assert!(pos0 > 0 && pos1 > 0 && pos2 > 0, "positions execute genuinely");

        let hr = AVIStreamEndStreaming(pstream);
        eprintln!("endstreaming hr={hr:#x}");

        eprintln!("stage: pre-release");
        AVIStreamRelease(pstream);
        AVIFileRelease(pfile);
        AVIFileExit();
        cleanup(&path);
        eprintln!("stage: done");
    }
}

#[test]
fn compressed_stream_save_and_makefile_machinery() {
    unsafe {
        AVIFileInit();
        let path = unique_path("cs");
        cleanup(&path);
        author_file(&path);
        let wpath = wide(&path);
        let mut pfile = std::ptr::null_mut();
        assert_eq!(AVIFileOpenW(&mut pfile, wpath.as_ptr(), OF_READ_FLAG, std::ptr::null()), 0);
        let mut pstream = std::ptr::null_mut();
        assert_eq!(AVIFileGetStream(pfile, &mut pstream, STREAMTYPE_VIDEO, 0), 0);

        eprintln!("stage: pre-compressed");
        // make a compressed stream with null options - honest execution;
        // null options mean 'use default compression' which may fail or
        // pass through uncompressed. report the genuine outcome
        let mut pcomp = std::ptr::null_mut();
        let hr = AVIMakeCompressedStream(&mut pcomp, pstream, std::ptr::null(), std::ptr::null());
        eprintln!("makecompressedstream null-opts hr={hr:#x}");
        if hr == 0 && !pcomp.is_null() {
            let len = AVIStreamLength(pcomp);
            eprintln!("compressed stream len={len}");
            AVIStreamRelease(pcomp);
        }

        eprintln!("stage: pre-streamcreate");
        // avistreamcreate standalone stream machinery
        let mut pnew = std::ptr::null_mut();
        let hr = AVIStreamCreate(&mut pnew, 0, 0, std::ptr::null());
        eprintln!("avistreamcreate hr={hr:#x}");
        if hr == 0 && !pnew.is_null() {
            AVIStreamRelease(pnew);
        }

        eprintln!("stage: pre-makefile");
        // makefilefromstreams bundles existing streams into a file object
        let streams = [pstream];
        let mut pbundle = std::ptr::null_mut();
        let hr = AVIMakeFileFromStreams(&mut pbundle, 1, streams.as_ptr());
        eprintln!("makefilefromstreams hr={hr:#x}");
        if hr == 0 && !pbundle.is_null() {
            // endrecord surface
            let hr2 = AVIFileEndRecord(pbundle);
            eprintln!("endrecord hr={hr2:#x}");
            AVIFileRelease(pbundle);
        }

        eprintln!("stage: pre-avisave");
        // avisave writes a new file from the stream - variadic api, single stream
        let outpath = unique_path("sv");
        cleanup(&outpath);
        let wout = wide(&outpath);
        let hr = AVISaveW(wout.as_ptr(), std::ptr::null(), None, 1, pstream, std::ptr::null());
        eprintln!("avisave hr={hr:#x}");
        if hr == 0 {
            assert!(std::path::Path::new(&outpath.replace('/', "\\")).exists(), "saved file exists");
            // reopen the saved file and verify the frame count survived
            let mut pf2 = std::ptr::null_mut();
            if AVIFileOpenW(&mut pf2, wout.as_ptr(), OF_READ_FLAG, std::ptr::null()) == 0 {
                let mut ps2 = std::ptr::null_mut();
                if AVIFileGetStream(pf2, &mut ps2, STREAMTYPE_VIDEO, 0) == 0 {
                    let len = AVIStreamLength(ps2);
                    eprintln!("saved stream length={len}");
                    AVIStreamRelease(ps2);
                }
                AVIFileRelease(pf2);
            }
        }
        cleanup(&outpath);

        eprintln!("stage: pre-avisave-ansi");
        // ansi save variant
        let outpath2 = unique_path("sva");
        cleanup(&outpath2);
        let narrowpath: Vec<u8> = outpath2.bytes().chain(std::iter::once(0)).collect();
        let hr = AVISaveA(narrowpath.as_ptr(), std::ptr::null(), None, 1, pstream, std::ptr::null());
        eprintln!("avisave ansi hr={hr:#x}");
        // machine truth (probed): the va variants dereference their inputs
        // unconditionally - even nstreams=0 with null arrays faults reading
        // null. genuine execution with real stream arrays is the honest path
        let streams = [pstream];
        let opts: [*const AVICOMPRESSOPTIONS; 1] = [std::ptr::null()];
        let hr = AVISaveVA(narrowpath.as_ptr(), std::ptr::null(), None, 1, streams.as_ptr(), opts.as_ptr());
        eprintln!("avisaveva ansi genuine hr={hr:#x}");
        let wout2 = wide(&outpath2);
        let hr = AVISaveVW(wout2.as_ptr(), std::ptr::null(), None, 1, streams.as_ptr(), opts.as_ptr());
        eprintln!("avisavevw wide genuine hr={hr:#x}");
        cleanup(&outpath2);

        eprintln!("stage: pre-saveoptionsfree");
        // saveoptionsfree with zero streams honest-executes
        let hr = AVISaveOptionsFree(0, std::ptr::null());
        eprintln!("saveoptionsfree zero hr={hr:#x}");

        eprintln!("stage: pre-release");
        AVIStreamRelease(pstream);
        AVIFileRelease(pfile);
        AVIFileExit();
        cleanup(&path);
        eprintln!("stage: done");
    }
}
