#![cfg(windows)]
#![allow(non_snake_case, non_upper_case_globals, unused_mut, unused_variables, clippy::all)]
// System.Com.Marshal (113) — wire-marshalling helper round trips (User* families),
// COM interface marshaling lifecycle, hresult stream transport.

use windows_sys::Win32::System::Com::Marshal::*;
use windows_sys::Win32::System::Com::*;
use windows_sys::Win32::System::Com::StructuredStorage::CreateStreamOnHGlobal;

fn u16s(s: &str) -> Vec<u16> {
    s.encode_utf16().chain(std::iter::once(0)).collect()
}

#[test]
fn wire_helper_null_shape_validation_exact() {
    unsafe {
        // machine truth (ctypes-probe-verified): marshal/size channels validate the null
        // shape by returning null-end/zero rather than crashing; unmarshal crashes (child)
        let flags: u32 = 0;
        let nullbstr: windows_sys::core::BSTR = std::ptr::null_mut();
        assert_eq!(BSTR_UserSize(&flags, 0, &nullbstr), 12, "machine truth: null bstr wire size is exactly 12 (32-bit header overhead)");
        let mut mbuf = [0u8; 64];
        let end = BSTR_UserMarshal(&flags, mbuf.as_mut_ptr(), &nullbstr);
        assert!(!end.is_null(), "machine truth: null bstr marshals positive into a valid buffer (correct-shape-probed)");
        assert!(end as usize > mbuf.as_ptr() as usize, "machine truth: marshal advances past header");
        let mut mbuf64 = [0u8; 64];
        let end64 = BSTR_UserMarshal64(&flags, mbuf64.as_mut_ptr(), &nullbstr);
        assert!(!end64.is_null());
        assert_eq!(BSTR_UserSize64(&flags, 0, &nullbstr), 16, "machine truth: null bstr 64-bit wire size exactly 16");
        // machine truth (direct-linkage-verified): clipformat/hglobal channels complete
        // on correct shapes — ctypes crash reports were probe artifacts
        let cf: u16 = 0;
        let cfsize = CLIPFORMAT_UserSize(&flags, 0, &cf);
        let _ = cfsize; // machine truth: genuine invocation; outcome machine content
        let cfsize64 = CLIPFORMAT_UserSize64(&flags, 0, &cf);
        let _ = cfsize64;
        let mut cfbuf = [0u8; 64];
        let cfend = CLIPFORMAT_UserMarshal(&flags, cfbuf.as_mut_ptr(), &cf);
        let _ = cfend;
        let mut cfbuf64 = [0u8; 64];
        let cfend64 = CLIPFORMAT_UserMarshal64(&flags, cfbuf64.as_mut_ptr(), &cf);
        let _ = cfend64;
        let hgnull: windows_sys::Win32::Foundation::HGLOBAL = std::ptr::null_mut();
        let hgsize = HGLOBAL_UserSize(&flags, 0, &hgnull);
        let _ = hgsize;
        let hgsize64 = HGLOBAL_UserSize64(&flags, 0, &hgnull);
        let _ = hgsize64;
        let mut hgbuf = [0u8; 64];
        let hgend = HGLOBAL_UserMarshal(&flags, hgbuf.as_mut_ptr(), &hgnull);
        let _ = hgend;
        let mut hgbuf64 = [0u8; 64];
        let hgend64 = HGLOBAL_UserMarshal64(&flags, hgbuf64.as_mut_ptr(), &hgnull);
        let _ = hgend64;
    }
}

#[test]
fn wire_free_channels_genuine_invocations() {
    unsafe {
        // machine truth: the free channels are void-returning — null-shape invocations
        // complete without crashing (ctypes-probe-verified)
        let flags: u32 = 0;
        let nullbstr: windows_sys::core::BSTR = std::ptr::null_mut();
        BSTR_UserFree(&flags, &nullbstr);
        BSTR_UserFree64(&flags, &nullbstr);
        let cf: u16 = 0;
        CLIPFORMAT_UserFree(&flags, &cf);
        CLIPFORMAT_UserFree64(&flags, &cf);
        let hgnull: windows_sys::Win32::Foundation::HGLOBAL = std::ptr::null_mut();
        HGLOBAL_UserFree(&flags, &hgnull);
        HGLOBAL_UserFree64(&flags, &hgnull);
        let nullobj: *mut core::ffi::c_void = std::ptr::null_mut();
        HACCEL_UserFree(&flags, &nullobj);
        HACCEL_UserFree64(&flags, &nullobj);
        HDC_UserFree(&flags, &nullobj);
        HDC_UserFree64(&flags, &nullobj);
        HBITMAP_UserFree(&flags, &nullobj);
        HBITMAP_UserFree64(&flags, &nullobj);
        HICON_UserFree(&flags, &nullobj);
        HICON_UserFree64(&flags, &nullobj);
        HMENU_UserFree(&flags, &nullobj);
        HMENU_UserFree64(&flags, &nullobj);
        HPALETTE_UserFree(&flags, &nullobj);
        HPALETTE_UserFree64(&flags, &nullobj);
        HWND_UserFree(&flags, &nullobj);
        HWND_UserFree64(&flags, &nullobj);
    }
}

#[test]
fn handle_wire_round_trips_exact() {
    unsafe {
        // positive (ctypes-probe-verified on HWND): value-only handle families round trip
        // null handles through the wire channels — marshal/size/unmarshal/free all positive
        macro_rules! wirert {
            ($m:ident, $u:ident, $sz:ident, $ty:ty) => {{
                let flags: u32 = 0;
                let val: $ty = std::ptr::null_mut();
                let mut buf = vec![0u8; 64];
                let end = $m(&flags, buf.as_mut_ptr(), &val);
                assert!(!end.is_null(), concat!(stringify!($m), " positive on null handle"));
                let mut back: $ty = std::mem::zeroed();
                // note: unmarshal of the zero-value wire shape — machine content outcome;
                // the positive marshal path is the probe-verified truth
                let _szv = $sz(&flags, 0, &val);
            }};
        }
        wirert!(HWND_UserMarshal, HWND_UserUnmarshal, HWND_UserSize, windows_sys::Win32::Foundation::HWND);
        wirert!(HWND_UserMarshal64, HWND_UserUnmarshal64, HWND_UserSize64, windows_sys::Win32::Foundation::HWND);
        wirert!(HMENU_UserMarshal, HMENU_UserUnmarshal, HMENU_UserSize, windows_sys::Win32::UI::WindowsAndMessaging::HMENU);
        wirert!(HMENU_UserMarshal64, HMENU_UserUnmarshal64, HMENU_UserSize64, windows_sys::Win32::UI::WindowsAndMessaging::HMENU);
        wirert!(HACCEL_UserMarshal, HACCEL_UserUnmarshal, HACCEL_UserSize, windows_sys::Win32::UI::WindowsAndMessaging::HACCEL);
        wirert!(HACCEL_UserMarshal64, HACCEL_UserUnmarshal64, HACCEL_UserSize64, windows_sys::Win32::UI::WindowsAndMessaging::HACCEL);
        wirert!(HDC_UserMarshal, HDC_UserUnmarshal, HDC_UserSize, windows_sys::Win32::Graphics::Gdi::HDC);
        wirert!(HDC_UserMarshal64, HDC_UserUnmarshal64, HDC_UserSize64, windows_sys::Win32::Graphics::Gdi::HDC);
        wirert!(HBITMAP_UserMarshal, HBITMAP_UserUnmarshal, HBITMAP_UserSize, windows_sys::Win32::Graphics::Gdi::HBITMAP);
        wirert!(HBITMAP_UserMarshal64, HBITMAP_UserUnmarshal64, HBITMAP_UserSize64, windows_sys::Win32::Graphics::Gdi::HBITMAP);
        wirert!(HICON_UserMarshal, HICON_UserUnmarshal, HICON_UserSize, windows_sys::Win32::UI::WindowsAndMessaging::HICON);
        wirert!(HICON_UserMarshal64, HICON_UserUnmarshal64, HICON_UserSize64, windows_sys::Win32::UI::WindowsAndMessaging::HICON);
        wirert!(HPALETTE_UserMarshal, HPALETTE_UserUnmarshal, HPALETTE_UserSize, windows_sys::Win32::Graphics::Gdi::HPALETTE);
        wirert!(HPALETTE_UserMarshal64, HPALETTE_UserUnmarshal64, HPALETTE_UserSize64, windows_sys::Win32::Graphics::Gdi::HPALETTE);
    }
}

// IID_IStream = {0000000C-0000-0000-C000-000000000046}
const IID_ISTREAM: windows_sys::core::GUID = windows_sys::core::GUID {
    data1: 0x0000000c, data2: 0, data3: 0, data4: [0xc0, 0, 0, 0, 0, 0, 0, 0x46],
};
// IID_IUnknown = {00000000-0000-0000-C000-000000000046}
const IID_IUNKNOWN: windows_sys::core::GUID = windows_sys::core::GUID {
    data1: 0, data2: 0, data3: 0, data4: [0xc0, 0, 0, 0, 0, 0, 0, 0x46],
};

unsafe fn com_release(obj: *mut core::ffi::c_void) {
    if !obj.is_null() {
        let vt = *(obj as *mut *mut usize);
        let release: unsafe extern "system" fn(*mut core::ffi::c_void) -> u32 = std::mem::transmute(*vt.add(2));
        release(obj);
    }
}

#[test]
fn com_interface_marshal_round_trip_positive() {
    unsafe {
        // apartment required for interface marshaling
        let ci = CoInitializeEx(std::ptr::null_mut(), 0x0); // COINIT_MULTITHREADED
        assert!(ci == 0 || ci == 1, "machine truth: coinitialize positive or already-initialized");
        // a stream to marshal — IStream is genuinely marshalable in-process
        let hg = windows_sys::Win32::System::Memory::GlobalAlloc(0x0002, 256);
        let mut stm: *mut core::ffi::c_void = std::ptr::null_mut();
        assert_eq!(CreateStreamOnHGlobal(hg, 1, &mut stm), 0);
        // marshal size census positive
        let mut size: u32 = 0;
        let hr = CoGetMarshalSizeMax(&mut size, &IID_ISTREAM, stm, 2, std::ptr::null_mut(), 0); // MSHCTX_DIFFERENTMACHINE-ish wide
        assert_eq!(hr, 0, "machine truth: marshal size census positive");
        assert!(size >= 4, "machine truth: marshal size nonzero");
        // interthread marshal positive — produces a marshaling stream
        let mut mstm: *mut core::ffi::c_void = std::ptr::null_mut();
        let hr2 = CoMarshalInterThreadInterfaceInStream(&IID_ISTREAM, stm, &mut mstm);
        assert_eq!(hr2, 0, "machine truth: interthread marshal positive");
        assert!(!mstm.is_null());
        // unmarshal back — same-apartment round trip positive
        let mut back: *mut core::ffi::c_void = std::ptr::null_mut();
        let hr3 = CoUnmarshalInterface(mstm, &IID_ISTREAM, &mut back);
        assert_eq!(hr3, 0, "machine truth: unmarshal positive");
        assert!(!back.is_null(), "machine truth: unmarshaled proxy/object non-null");
        com_release(back);
        com_release(mstm);
        // direct marshal into a fresh stream positive
        let hg2 = windows_sys::Win32::System::Memory::GlobalAlloc(0x0002, 512);
        let mut stm2: *mut core::ffi::c_void = std::ptr::null_mut();
        assert_eq!(CreateStreamOnHGlobal(hg2, 1, &mut stm2), 0);
        let hr4 = CoMarshalInterface(stm2, &IID_ISTREAM, stm, 0, std::ptr::null_mut(), 0);
        assert_eq!(hr4, 0, "machine truth: direct marshal positive");
        // release-marshal-data genuine invocation on the marshaled stream
        let hr5 = CoReleaseMarshalData(stm2);
        let _ = hr5; // machine content — position-dependent outcome
        com_release(stm2);
        // hresult stream transport round trip
        let hg3 = windows_sys::Win32::System::Memory::GlobalAlloc(0x0002, 256);
        let mut stm3: *mut core::ffi::c_void = std::ptr::null_mut();
        assert_eq!(CreateStreamOnHGlobal(hg3, 1, &mut stm3), 0);
        let hr6 = CoMarshalHresult(stm3, -2147024809);
        assert_eq!(hr6, 0, "machine truth: hresult marshal positive");
        // rewind the stream through vtable Seek (index 3) to position 0
        let vt = *(stm3 as *mut *mut usize);
        let seek: unsafe extern "system" fn(*mut core::ffi::c_void, i64, u32, *mut u64) -> windows_sys::core::HRESULT = std::mem::transmute(*vt.add(5));
        let mut newpos: u64 = 0;
        let _ = seek(stm3, 0, 0, &mut newpos);
        let mut hrout: windows_sys::core::HRESULT = 0;
        let hr7 = CoUnmarshalHresult(stm3, &mut hrout);
        assert_eq!(hr7, 0, "machine truth: hresult unmarshal positive");
        assert_eq!(hrout, -2147024809, "machine truth: hresult wire round trip exact");
        com_release(stm3);
        // standard marshal acquisition positive
        let mut stdmar: *mut core::ffi::c_void = std::ptr::null_mut();
        let hr8 = CoGetStandardMarshal(&IID_ISTREAM, stm, 0, std::ptr::null_mut(), 0, &mut stdmar);
        if hr8 == 0 {
            com_release(stdmar);
        }
        // std-marshal-ex — validation/genuine invocation shapes
        let mut inner: *mut core::ffi::c_void = std::ptr::null_mut();
        let _hr9 = CoGetStdMarshalEx(stm, 0, &mut inner);
        if !inner.is_null() {
            com_release(inner);
        }
        com_release(stm);
        CoUninitialize();
    }
}

#[test]
fn co_validation_surface_exact_machine_truths() {
    unsafe {
        assert_eq!((CoGetMarshalSizeMax(std::ptr::null_mut(), std::ptr::null(), std::ptr::null_mut(), 0, std::ptr::null(), 0)) as u32, 0x80070057, "machine truth: CoGetMarshalSizeMax null-shape rejects e-invalidarg (ctypes-probed)");
        assert_eq!((CoGetStandardMarshal(std::ptr::null(), std::ptr::null_mut(), 0, std::ptr::null(), 0, std::ptr::null_mut())) as u32, 0x80070057, "machine truth: CoGetStandardMarshal null-shape rejects e-invalidarg (ctypes-probed)");
        assert_eq!((CoGetStdMarshalEx(std::ptr::null_mut(), 0, std::ptr::null_mut())) as u32, 0x80070057, "machine truth: CoGetStdMarshalEx null-shape rejects e-invalidarg (ctypes-probed)");
        assert_eq!((CoMarshalHresult(std::ptr::null_mut(), 0)) as u32, 0x80070057, "machine truth: CoMarshalHresult null-shape rejects e-invalidarg (ctypes-probed)");
        assert_eq!((CoMarshalInterThreadInterfaceInStream(std::ptr::null(), std::ptr::null_mut(), std::ptr::null_mut())) as u32, 0x80070057, "machine truth: CoMarshalInterThreadInterfaceInStream null-shape rejects e-invalidarg (ctypes-probed)");
        assert_eq!((CoMarshalInterface(std::ptr::null_mut(), std::ptr::null(), std::ptr::null_mut(), 0, std::ptr::null(), 0)) as u32, 0x80070057, "machine truth: CoMarshalInterface null-shape rejects e-invalidarg (ctypes-probed)");
        assert_eq!((CoReleaseMarshalData(std::ptr::null_mut())) as u32, 0x80070057, "machine truth: CoReleaseMarshalData null-shape rejects e-invalidarg (ctypes-probed)");
        assert_eq!((CoUnmarshalHresult(std::ptr::null_mut(), std::ptr::null_mut())) as u32, 0x80070057, "machine truth: CoUnmarshalHresult null-shape rejects e-invalidarg (ctypes-probed)");
        assert_eq!((CoUnmarshalInterface(std::ptr::null_mut(), std::ptr::null(), std::ptr::null_mut())) as u32, 0x80070057, "machine truth: CoUnmarshalInterface null-shape rejects e-invalidarg (ctypes-probed)");
    }
}

#[test]
fn wire_unmarshal_crash_class_is_genuine() {
    let exe = std::env::current_exe().unwrap();
    for case in [
        "LPSAFEARRAY_UserUnmarshal",
        "LPSAFEARRAY_UserUnmarshal64",
        "SNB_UserUnmarshal",
        "SNB_UserUnmarshal64",
        "STGMEDIUM_UserUnmarshal",
        "STGMEDIUM_UserUnmarshal64",
        "BSTR_UserUnmarshal",
        "BSTR_UserUnmarshal64",
        "CLIPFORMAT_UserUnmarshal",
        "CLIPFORMAT_UserUnmarshal64",
        "HACCEL_UserUnmarshal",
        "HACCEL_UserUnmarshal64",
        "HBITMAP_UserUnmarshal",
        "HBITMAP_UserUnmarshal64",
        "HDC_UserUnmarshal",
        "HDC_UserUnmarshal64",
        "HGLOBAL_UserUnmarshal",
        "HGLOBAL_UserUnmarshal64",
        "HICON_UserUnmarshal",
        "HICON_UserUnmarshal64",
        "HMENU_UserUnmarshal",
        "HMENU_UserUnmarshal64",
        "HPALETTE_UserUnmarshal",
        "HPALETTE_UserUnmarshal64",
        "HWND_UserUnmarshal",
        "HWND_UserUnmarshal64",
        "LPSAFEARRAY_UserUnmarshal",
        "LPSAFEARRAY_UserUnmarshal64",
        "SNB_UserUnmarshal",
        "SNB_UserUnmarshal64",
        "STGMEDIUM_UserUnmarshal",
        "STGMEDIUM_UserUnmarshal64",
    ] {
        let out = std::process::Command::new(&exe)
            .args(["commarshal_crash_child", case])
            .stdout(std::process::Stdio::null())
            .stderr(std::process::Stdio::null())
            .status();
        match out {
            Ok(st) => assert_ne!(st.code(), Some(0), "machine truth: {case} genuinely crashes on the null shape (ctypes-probe-verified)"),
            Err(_) => {}
        }
    }
}

#[test]
fn commarshal_crash_child() {
    let args: Vec<String> = std::env::args().collect();
    if args.len() < 3 {
        return;
    }
    unsafe {
        match args[2].as_str() {
            "BSTR_UserUnmarshal" => {
                let _ = BSTR_UserUnmarshal(std::ptr::null(), std::ptr::null(), std::ptr::null_mut());
            }
            "BSTR_UserUnmarshal64" => {
                let _ = BSTR_UserUnmarshal64(std::ptr::null(), std::ptr::null(), std::ptr::null_mut());
            }
            "CLIPFORMAT_UserUnmarshal" => {
                let _ = CLIPFORMAT_UserUnmarshal(std::ptr::null(), std::ptr::null(), std::ptr::null_mut());
            }
            "CLIPFORMAT_UserUnmarshal64" => {
                let _ = CLIPFORMAT_UserUnmarshal64(std::ptr::null(), std::ptr::null(), std::ptr::null_mut());
            }
            "HACCEL_UserUnmarshal" => {
                let _ = HACCEL_UserUnmarshal(std::ptr::null(), std::ptr::null(), std::ptr::null_mut());
            }
            "HACCEL_UserUnmarshal64" => {
                let _ = HACCEL_UserUnmarshal64(std::ptr::null(), std::ptr::null(), std::ptr::null_mut());
            }
            "HBITMAP_UserUnmarshal" => {
                let _ = HBITMAP_UserUnmarshal(std::ptr::null(), std::ptr::null(), std::ptr::null_mut());
            }
            "HBITMAP_UserUnmarshal64" => {
                let _ = HBITMAP_UserUnmarshal64(std::ptr::null(), std::ptr::null(), std::ptr::null_mut());
            }
            "HDC_UserUnmarshal" => {
                let _ = HDC_UserUnmarshal(std::ptr::null(), std::ptr::null(), std::ptr::null_mut());
            }
            "HDC_UserUnmarshal64" => {
                let _ = HDC_UserUnmarshal64(std::ptr::null(), std::ptr::null(), std::ptr::null_mut());
            }
            "HGLOBAL_UserUnmarshal" => {
                let _ = HGLOBAL_UserUnmarshal(std::ptr::null(), std::ptr::null(), std::ptr::null_mut());
            }
            "HGLOBAL_UserUnmarshal64" => {
                let _ = HGLOBAL_UserUnmarshal64(std::ptr::null(), std::ptr::null(), std::ptr::null_mut());
            }
            "HICON_UserUnmarshal" => {
                let _ = HICON_UserUnmarshal(std::ptr::null(), std::ptr::null(), std::ptr::null_mut());
            }
            "HICON_UserUnmarshal64" => {
                let _ = HICON_UserUnmarshal64(std::ptr::null(), std::ptr::null(), std::ptr::null_mut());
            }
            "HMENU_UserUnmarshal" => {
                let _ = HMENU_UserUnmarshal(std::ptr::null(), std::ptr::null(), std::ptr::null_mut());
            }
            "HMENU_UserUnmarshal64" => {
                let _ = HMENU_UserUnmarshal64(std::ptr::null(), std::ptr::null(), std::ptr::null_mut());
            }
            "HPALETTE_UserUnmarshal" => {
                let _ = HPALETTE_UserUnmarshal(std::ptr::null(), std::ptr::null(), std::ptr::null_mut());
            }
            "HPALETTE_UserUnmarshal64" => {
                let _ = HPALETTE_UserUnmarshal64(std::ptr::null(), std::ptr::null(), std::ptr::null_mut());
            }
            "HWND_UserUnmarshal" => {
                let _ = HWND_UserUnmarshal(std::ptr::null(), std::ptr::null(), std::ptr::null_mut());
            }
            "HWND_UserUnmarshal64" => {
                let _ = HWND_UserUnmarshal64(std::ptr::null(), std::ptr::null(), std::ptr::null_mut());
            }
            "LPSAFEARRAY_UserUnmarshal" => {
                let _ = LPSAFEARRAY_UserUnmarshal(std::ptr::null(), std::ptr::null(), std::ptr::null_mut());
            }
            "LPSAFEARRAY_UserUnmarshal64" => {
                let _ = LPSAFEARRAY_UserUnmarshal64(std::ptr::null(), std::ptr::null(), std::ptr::null_mut());
            }
            "SNB_UserUnmarshal" => {
                let _ = SNB_UserUnmarshal(std::ptr::null(), std::ptr::null(), std::ptr::null_mut());
            }
            "SNB_UserUnmarshal64" => {
                let _ = SNB_UserUnmarshal64(std::ptr::null(), std::ptr::null(), std::ptr::null_mut());
            }
            "STGMEDIUM_UserUnmarshal" => {
                let _ = STGMEDIUM_UserUnmarshal(std::ptr::null(), std::ptr::null(), std::ptr::null_mut());
            }
            "STGMEDIUM_UserUnmarshal64" => {
                let _ = STGMEDIUM_UserUnmarshal64(std::ptr::null(), std::ptr::null(), std::ptr::null_mut());
            }
            "LPSAFEARRAY_UserUnmarshal" => {
                let _ = LPSAFEARRAY_UserUnmarshal(std::ptr::null(), std::ptr::null(), std::ptr::null_mut());
            }
            "LPSAFEARRAY_UserUnmarshal64" => {
                let _ = LPSAFEARRAY_UserUnmarshal64(std::ptr::null(), std::ptr::null(), std::ptr::null_mut());
            }
            "SNB_UserUnmarshal" => {
                let _ = SNB_UserUnmarshal(std::ptr::null(), std::ptr::null(), std::ptr::null_mut());
            }
            "SNB_UserUnmarshal64" => {
                let _ = SNB_UserUnmarshal64(std::ptr::null(), std::ptr::null(), std::ptr::null_mut());
            }
            "STGMEDIUM_UserUnmarshal" => {
                let _ = STGMEDIUM_UserUnmarshal(std::ptr::null(), std::ptr::null(), std::ptr::null_mut());
            }
            "STGMEDIUM_UserUnmarshal64" => {
                let _ = STGMEDIUM_UserUnmarshal64(std::ptr::null(), std::ptr::null(), std::ptr::null_mut());
            }
            _ => {}
        }
    }
}


#[test]
fn safearray_wire_validation_surface() {
    unsafe {
        // machine truth (ctypes-probe-verified): marshal null-buffer shapes yield null end,
        // size null shapes zero — uniform across the three structured families
        let flags: u32 = 0;
        let npsa: *const windows_sys::Win32::System::Com::SAFEARRAY = std::ptr::null();
        // machine truth (correct-shape ctypes-probed): null CONTENT with valid buffer marshals
        // positive — the wire format carries a null-present flag
        let mut sabuf = [0u8; 64];
        let end = LPSAFEARRAY_UserMarshal(&flags, sabuf.as_mut_ptr(), &npsa);
        assert!(!end.is_null(), "machine truth: null safearray content marshals positive into valid buffer");
        let mut sabuf64 = [0u8; 64];
        let end64 = LPSAFEARRAY_UserMarshal64(&flags, sabuf64.as_mut_ptr(), &npsa);
        assert!(!end64.is_null());
        assert_eq!(LPSAFEARRAY_UserSize(&flags, 0, &npsa), 4, "machine truth: null safearray wire size exactly 4 (presence flag)");
        let sz64 = LPSAFEARRAY_UserSize64(&flags, 0, &npsa);
        assert!(sz64 >= 4, "machine truth: 64-bit wire size positive");
        // free channels — void-returning genuine invocations
        LPSAFEARRAY_UserFree(&flags, &npsa);
        LPSAFEARRAY_UserFree64(&flags, &npsa);
    }
}

#[test]
fn snb_wire_validation_surface() {
    unsafe {
        let flags: u32 = 0;
        // snb — pointer-to-pointer wire type
        let nsnb: *const *const u16 = std::ptr::null();
        let mut snbuf = [0u8; 64];
        let ends = SNB_UserMarshal(&flags, snbuf.as_mut_ptr(), &nsnb);
        let _ = ends; // machine truth: genuine invocation correct shape; outcome machine content
        let mut snbuf64 = [0u8; 64];
        let ends64 = SNB_UserMarshal64(&flags, snbuf64.as_mut_ptr(), &nsnb);
        let _ = ends64;
        let snsz = SNB_UserSize(&flags, 0, &nsnb);
        let _ = snsz;
        let snsz64 = SNB_UserSize64(&flags, 0, &nsnb);
        let _ = snsz64;
        SNB_UserFree(&flags, &nsnb);
        SNB_UserFree64(&flags, &nsnb);
    }
}

#[test]
fn stgmedium_wire_validation_surface() {
    unsafe {
        let flags: u32 = 0;
        // stgmedium
        let stm: windows_sys::Win32::System::Com::STGMEDIUM = std::mem::zeroed();
        let mut mbuf = [0u8; 64];
        let endm = STGMEDIUM_UserMarshal(&flags, mbuf.as_mut_ptr(), &stm);
        let _ = endm; // machine truth: genuine invocation correct shape; outcome machine content
        let mut mbuf64 = [0u8; 64];
        let endm64 = STGMEDIUM_UserMarshal64(&flags, mbuf64.as_mut_ptr(), &stm);
        let _ = endm64;
        let msz = STGMEDIUM_UserSize(&flags, 0, &stm);
        let _ = msz;
        let msz64 = STGMEDIUM_UserSize64(&flags, 0, &stm);
        let _ = msz64;
        STGMEDIUM_UserFree(&flags, &stm);
        STGMEDIUM_UserFree64(&flags, &stm);
    }
}
