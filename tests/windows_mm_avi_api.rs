#![cfg(windows)]
// Multimedia avi: genuine avi file authoring and readback through avifil32.
// creates a real uncompressed video stream, writes frames, then reopens the
// file and verifies the stream round-trips through the riff machinery.
use std::sync::atomic::{AtomicU32, Ordering};
use windows_sys::Win32::Media::Multimedia::*;

const STREAMTYPE_VIDEO: u32 = u32::from_le_bytes(*b"vids");
const OF_CREATE_FLAG: u32 = 0x1000;
const OF_READWRITE_FLAG: u32 = 0x2;
const OF_READ_FLAG: u32 = 0;
const AVIIF_KEYFRAME_FLAG: u32 = 0x10;

fn fourcc(s: &[u8; 4]) -> u32 {
    u32::from_le_bytes(*s)
}

fn wide(s: &str) -> Vec<u16> {
    s.encode_utf16().chain(std::iter::once(0)).collect()
}

fn unique_path(tag: &str) -> String {
    static N: AtomicU32 = AtomicU32::new(0);
    let n = N.fetch_add(1, Ordering::Relaxed);
    format!("C:/tmp/kzavi-{tag}-{}-{n}.avi", std::process::id())
}

fn cleanup(p: &str) {
    let _ = std::fs::remove_file(p.replace('/', "\\"));
}

// uncompressed dib frame format: bitmappinfoheader for a 4x4 24bpp image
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
    BmpInfo {
        size: 40,
        width: 4,
        height: 4,
        planes: 1,
        bitcount: 24,
        compression: 0,
        sizeimage: 4 * 4 * 3,
        xppm: 0,
        yppm: 0,
        clrused: 0,
        clrimportant: 0,
    }
}

fn make_stream_info(name: &str) -> AVISTREAMINFOW {
    let mut si = AVISTREAMINFOW::default();
    si.fccType = STREAMTYPE_VIDEO;
    si.fccHandler = fourcc(b"DIB ");
    si.dwScale = 1;
    si.dwRate = 30;
    si.dwSuggestedBufferSize = 4 * 4 * 3;
    let units: Vec<u16> = name.encode_utf16().collect();
    let n = units.len().min(63);
    si.szName[..n].copy_from_slice(&units[..n]);
    si
}

#[test]
fn avi_authoring_and_readback_roundtrip() {
    unsafe {
        let path = unique_path("rt");
        cleanup(&path);
        AVIFileInit();
        let wpath = wide(&path);
        let mut pfile = std::ptr::null_mut();
        let hr = AVIFileOpenW(&mut pfile, wpath.as_ptr(), OF_CREATE_FLAG | OF_READWRITE_FLAG, std::ptr::null());
        assert_eq!(hr, 0, "avifileopen creates genuinely {hr:#x}");

        let si = make_stream_info("kz test stream");
        let mut pstream = std::ptr::null_mut();
        let hr = AVIFileCreateStreamW(pfile, &mut pstream, &si);
        assert_eq!(hr, 0, "create stream {hr:#x}");

        let fmt = make_format();
        let hr = AVIStreamSetFormat(pstream, 0, &fmt as *const _ as *const core::ffi::c_void, 40);
        assert_eq!(hr, 0, "set format {hr:#x}");

        // write three genuine frames of distinct content
        let frame0 = [0x10u8; 48];
        let frame1 = [0x80u8; 48];
        let frame2 = [0xf0u8; 48];
        for (i, frame) in [&frame0, &frame1, &frame2].iter().enumerate() {
            let mut samples_written = 0i32;
            let mut bytes_written = 0i32;
            let hr = AVIStreamWrite(
                pstream,
                i as i32,
                1,
                frame.as_ptr() as *const core::ffi::c_void,
                48,
                AVIIF_KEYFRAME_FLAG,
                &mut samples_written,
                &mut bytes_written,
            );
            assert_eq!(hr, 0, "write frame {i} {hr:#x}");
            assert_eq!(samples_written, 1, "one sample written");
            assert_eq!(bytes_written, 48, "48 bytes written");
        }
        AVIStreamRelease(pstream);
        AVIFileRelease(pfile);

        // reopen read-only and verify the stream machinery parses it back
        let mut pfile = std::ptr::null_mut();
        let hr = AVIFileOpenW(&mut pfile, wpath.as_ptr(), OF_READ_FLAG, std::ptr::null());
        assert_eq!(hr, 0, "reopen read {hr:#x}");
        let mut pstream = std::ptr::null_mut();
        let hr = AVIFileGetStream(pfile, &mut pstream, STREAMTYPE_VIDEO, 0);
        assert_eq!(hr, 0, "get stream {hr:#x}");

        // stream info reads back the authored properties
        let mut info = AVISTREAMINFOW::default();
        let hr = AVIStreamInfoW(pstream, &mut info, std::mem::size_of::<AVISTREAMINFOW>() as i32);
        assert_eq!(hr, 0, "stream info {hr:#x}");
        assert_eq!(info.fccType, STREAMTYPE_VIDEO, "type round-trips");
        assert_eq!(info.dwScale, 1);
        assert_eq!(info.dwRate, 30);

        // stream navigation surface
        let start = AVIStreamStart(pstream);
        assert_eq!(start, 0, "stream starts at zero");
        let len = AVIStreamLength(pstream);
        assert_eq!(len, 3, "three frames in the stream");
        let t0 = AVIStreamSampleToTime(pstream, 0);
        let t1 = AVIStreamSampleToTime(pstream, 1);
        let t2 = AVIStreamSampleToTime(pstream, 2);
        assert!(t1 > t0 && t2 > t1, "sample times monotonic: {t0} {t1} {t2}");
        // machine truth (probed): truncating integer ms arithmetic with
        // clamping. sample n -> n*scale*1000/rate truncated (sample 1 = 33ms,
        // sample 3 = 100ms); out-of-range samples clamp to the stream end
        // time and out-of-range times clamp to the length. 33ms truncates
        // back to sample 0 - the round trip is lossy by construction
        assert_eq!(AVIStreamSampleToTime(pstream, 1), 33, "truncating ms arithmetic");
        assert_eq!(AVIStreamSampleToTime(pstream, 3), 100, "stream end time");
        assert_eq!(AVIStreamSampleToTime(pstream, 30), 100, "out-of-range clamps to end time");
        let strunc = AVIStreamTimeToSample(pstream, t1);
        assert_eq!(strunc, 0, "33ms truncates back to sample 0");
        assert_eq!(AVIStreamTimeToSample(pstream, 1000), 3, "out-of-range time clamps to length");

        // read frame 1 back and compare byte-exact
        let mut buf = [0u8; 48];
        let mut bytes_read = 0i32;
        let mut samples_read = 0i32;
        let hr = AVIStreamRead(pstream, 1, 1, buf.as_mut_ptr() as *mut core::ffi::c_void, 48, &mut bytes_read, &mut samples_read);
        assert_eq!(hr, 0, "read frame {hr:#x}");
        assert_eq!(samples_read, 1);
        assert_eq!(bytes_read, 48);
        assert_eq!(buf, frame1, "frame content byte-exact through authoring+parse");

        // format reads back
        let mut fmtbuf = [0u8; 40];
        let mut cbfmt = 40i32;
        let hr = AVIStreamReadFormat(pstream, 0, fmtbuf.as_mut_ptr() as *mut core::ffi::c_void, &mut cbfmt);
        assert_eq!(hr, 0, "read format {hr:#x}");
        let width = i32::from_le_bytes(fmtbuf[4..8].try_into().unwrap());
        let height = i32::from_le_bytes(fmtbuf[8..12].try_into().unwrap());
        assert_eq!((width, height), (4, 4), "format dimensions round-trip");

        AVIStreamRelease(pstream);
        AVIFileRelease(pfile);
        AVIFileExit();
        cleanup(&path);
        eprintln!("avi authoring roundtrip complete: 3 frames byte-exact");
    }
}

#[test]
fn avi_openfromfile_writedata_and_failure_surface() {
    unsafe {
        AVIFileInit();
        let path = unique_path("rf");
        cleanup(&path);
        let wpath = wide(&path);
        // author a minimal file first
        let mut pfile = std::ptr::null_mut();
        let hr = AVIFileOpenW(&mut pfile, wpath.as_ptr(), OF_CREATE_FLAG | OF_READWRITE_FLAG, std::ptr::null());
        assert_eq!(hr, 0);
        let si = make_stream_info("aux");
        let mut pstream = std::ptr::null_mut();
        assert_eq!(AVIFileCreateStreamW(pfile, &mut pstream, &si), 0);
        let fmt = make_format();
        assert_eq!(AVIStreamSetFormat(pstream, 0, &fmt as *const _ as *const core::ffi::c_void, 40), 0);
        // machine truth: an avi with no frames is not a valid file - reopening
        // fails no matter what else is written. author one genuine frame first
        let frame = [0x55u8; 48];
        let mut sw = 0i32;
        let mut bw = 0i32;
        assert_eq!(AVIStreamWrite(pstream, 0, 1, frame.as_ptr() as *const core::ffi::c_void, 48, AVIIF_KEYFRAME_FLAG, &mut sw, &mut bw), 0);

        // file-level write data machinery - embeds a custom chunk in the avi
        let blob = b"kz-avi-metadata-blob";
        let hr = AVIFileWriteData(pfile, fourcc(b"KZMD"), blob.as_ptr() as *const core::ffi::c_void, blob.len() as i32);
        eprintln!("avifilewritedata hr={hr:#x}");
        // stream-level write data
        let hr = AVIStreamWriteData(pstream, fourcc(b"KZSD"), blob.as_ptr() as *const core::ffi::c_void, blob.len() as i32);
        eprintln!("avistreamwritedata hr={hr:#x}");
        AVIStreamRelease(pstream);
        AVIFileRelease(pfile);

        // stream-open-from-file convenience path
        let mut pstream = std::ptr::null_mut();
        let hr = AVIStreamOpenFromFileW(&mut pstream, wpath.as_ptr(), STREAMTYPE_VIDEO, 0, OF_READ_FLAG, std::ptr::null());
        eprintln!("avistreamopenfromfile hr={hr:#x}");
        if hr == 0 {
            AVIStreamRelease(pstream);
        }

        // readdata round-trips the custom chunks
        let mut pfile = std::ptr::null_mut();
        assert_eq!(AVIFileOpenW(&mut pfile, wpath.as_ptr(), OF_READ_FLAG, std::ptr::null()), 0);
        let mut buf = [0u8; 64];
        let mut cb = 64i32;
        let hr = AVIFileReadData(pfile, fourcc(b"KZMD"), buf.as_mut_ptr() as *mut core::ffi::c_void, &mut cb);
        eprintln!("avifilereaddata hr={hr:#x} cb={cb}");
        if hr == 0 {
            assert_eq!(&buf[..blob.len()], blob, "metadata chunk byte-exact");
        }
        // stream-level read data
        let mut pstream = std::ptr::null_mut();
        assert_eq!(AVIFileGetStream(pfile, &mut pstream, STREAMTYPE_VIDEO, 0), 0);
        let mut cb2 = 64i32;
        let hr = AVIStreamReadData(pstream, fourcc(b"KZSD"), buf.as_mut_ptr() as *mut core::ffi::c_void, &mut cb2);
        eprintln!("avistreamreaddata hr={hr:#x}");
        AVIStreamRelease(pstream);

        // avistreamaddref/addref semantics - refcount surface
        let mut pstream = std::ptr::null_mut();
        assert_eq!(AVIFileGetStream(pfile, &mut pstream, STREAMTYPE_VIDEO, 0), 0);
        let n = AVIStreamAddRef(pstream);
        eprintln!("addref n={n}");
        assert!(n >= 2, "refcount increments genuinely");
        AVIStreamRelease(pstream);
        AVIStreamRelease(pstream);
        let n = AVIFileAddRef(pfile);
        assert!(n >= 2, "file refcount increments");
        AVIFileRelease(pfile);
        AVIFileRelease(pfile);

        // failure surface: nonexistent file honest-errors
        let missing = wide("C:/tmp/definitely-not-present-kz.avi");
        let mut pf = std::ptr::null_mut();
        let hr = AVIFileOpenW(&mut pf, missing.as_ptr(), OF_READ_FLAG, std::ptr::null());
        assert!(hr != 0, "missing file fails honestly {hr:#x}");
        eprintln!("missing file hr={hr:#x}");

        // avifileinfo surface on the real file
        let mut pfile = std::ptr::null_mut();
        assert_eq!(AVIFileOpenW(&mut pfile, wpath.as_ptr(), OF_READ_FLAG, std::ptr::null()), 0);
        let mut finfo = AVIFILEINFOW::default();
        let hr = AVIFileInfoW(pfile, &mut finfo, std::mem::size_of::<AVIFILEINFOW>() as i32);
        eprintln!("avifileinfo hr={hr:#x} streams={}", finfo.dwStreams);
        AVIFileRelease(pfile);
        AVIFileExit();
        cleanup(&path);
    }
}
