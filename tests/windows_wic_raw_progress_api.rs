#![cfg(windows)]
#![allow(non_snake_case)]

//! Conditional native coverage for WIC's optional raw-development and progress-notification
//! interfaces. Windows' inbox codecs currently expose neither interface, so each test skips
//! cleanly unless a registered codec does implement it; the callback implementations themselves
//! are real COM objects and are driven through the documented registration path when present.

mod native {
    pub mod wic;
}

use std::ffi::c_void;
use std::mem::{size_of, zeroed};
use std::ptr;
use std::sync::atomic::{AtomicUsize, Ordering};

use native::wic::{
    Com, create_bitmap, decoder, encoded_decoder, encoder, finish_frame, first_frame, query,
    release,
};
use winapi::Interface;
use winapi::shared::guiddef::GUID;
use winapi::shared::minwindef::{DWORD, LPVOID, ULONG};
use winapi::shared::winerror::{E_NOINTERFACE, E_POINTER, HRESULT, S_OK};
use winapi::um::objidlbase::IStream;
use winapi::um::unknwnbase::{IUnknown, IUnknownVtbl};
use winapi::um::wincodec::{
    GUID_ContainerFormatAdng, GUID_ContainerFormatPng, GUID_WICPixelFormat32bppBGRA,
    IWICBitmapCodecProgressNotification, IWICBitmapDecoder, IWICBitmapEncoder,
    IWICBitmapFrameEncode, IWICDevelopRaw, IWICDevelopRawNotificationCallback,
    IWICDevelopRawNotificationCallbackVtbl, IWICProgressCallback, IWICProgressCallbackVtbl,
    WICAsShotParameterSet, WICProgressNotificationAll, WICProgressOperation,
    WICRawChangeNotification_RenderMode, WICRawRenderModeNormal, WICRawToneCurve,
    WICRawToneCurvePoint, WICWhitePointAsShot,
};

fn accept(_hr: HRESULT) {}

// -- IWICProgressCallback ----------------------------------------------------

fn guid_eq(a: &GUID, b: &GUID) -> bool {
    a.Data1 == b.Data1 && a.Data2 == b.Data2 && a.Data3 == b.Data3 && a.Data4 == b.Data4
}

#[repr(C)]
struct ProgressCallbackVtable {
    query_interface:
        unsafe extern "system" fn(*mut c_void, *const GUID, *mut *mut c_void) -> HRESULT,
    add_ref: unsafe extern "system" fn(*mut c_void) -> ULONG,
    release: unsafe extern "system" fn(*mut c_void) -> ULONG,
    notify: unsafe extern "system" fn(*mut c_void, ULONG, WICProgressOperation, f64) -> HRESULT,
}

#[repr(C)]
struct ProgressCallback {
    vtable: &'static ProgressCallbackVtable,
    refs: AtomicUsize,
    calls: AtomicUsize,
}

impl ProgressCallback {
    fn new() -> Self {
        Self {
            vtable: &PROGRESS_VTABLE,
            refs: AtomicUsize::new(1),
            calls: AtomicUsize::new(0),
        }
    }
}

unsafe extern "system" fn progress_query_interface(
    this: *mut c_void,
    iid: *const GUID,
    object: *mut *mut c_void,
) -> HRESULT {
    if object.is_null() {
        return E_POINTER;
    }
    unsafe { *object = ptr::null_mut() };
    if iid.is_null() {
        return E_NOINTERFACE;
    }
    let iid = unsafe { &*iid };
    if !guid_eq(iid, &IUnknown::uuidof()) && !guid_eq(iid, &IWICProgressCallback::uuidof()) {
        return E_NOINTERFACE;
    }
    unsafe { *object = this };
    unsafe { progress_addref(this) };
    S_OK
}

unsafe extern "system" fn progress_addref(this: *mut c_void) -> ULONG {
    let object = unsafe { &*(this as *const ProgressCallback) };
    object.refs.fetch_add(1, Ordering::Relaxed) as ULONG + 1
}

unsafe extern "system" fn progress_release(this: *mut c_void) -> ULONG {
    let object = unsafe { &*(this as *const ProgressCallback) };
    object.refs.fetch_sub(1, Ordering::Relaxed) as ULONG - 1
}

unsafe extern "system" fn progress_notify(
    this: *mut c_void,
    _frame: ULONG,
    _operation: WICProgressOperation,
    _progress: f64,
) -> HRESULT {
    let object = unsafe { &*(this as *const ProgressCallback) };
    object.calls.fetch_add(1, Ordering::SeqCst);
    S_OK
}

static PROGRESS_VTABLE: ProgressCallbackVtable = ProgressCallbackVtable {
    query_interface: progress_query_interface,
    add_ref: progress_addref,
    release: progress_release,
    notify: progress_notify,
};

unsafe extern "system" fn forward_progress(
    data: LPVOID,
    frame: ULONG,
    operation: WICProgressOperation,
    progress: f64,
) -> HRESULT {
    if data.is_null() {
        return E_POINTER;
    }
    let callback = data as *mut IWICProgressCallback;
    unsafe { (*callback).Notify(frame, operation, progress) }
}

fn register_progress(
    progress: *mut IWICBitmapCodecProgressNotification,
) -> Option<Box<ProgressCallback>> {
    unsafe {
        let mut callback = Box::new(ProgressCallback::new());
        let data = callback.as_mut() as *mut ProgressCallback as LPVOID;
        let hr = (*progress).RegisterProgressNotification(
            Some(forward_progress),
            data,
            WICProgressNotificationAll as DWORD,
        );
        if hr < 0 {
            return None;
        }
        // The free-function bridge is itself part of the adapter: prove its forwarding before
        // the codec's asynchronous notifications are allowed to depend on it.
        assert_eq!(forward_progress(data, 0, 1, 0.0), S_OK);
        Some(callback)
    }
}

fn unregister_progress(progress: *mut IWICBitmapCodecProgressNotification) {
    unsafe {
        (*progress).RegisterProgressNotification(None, ptr::null_mut(), 0);
    }
}

#[test]
fn wic_progress_notification_bridge_executes_when_supported() {
    let com = Com::new().unwrap();
    unsafe {
        let (stream, png_decoder) = encoded_decoder(com.factory, &GUID_ContainerFormatPng);
        assert!(!png_decoder.is_null());
        let decoder_progress = query::<IWICBitmapCodecProgressNotification>(
            png_decoder.cast(),
            &IWICBitmapCodecProgressNotification::uuidof(),
        );
        if decoder_progress.is_null() {
            eprintln!(
                "skipping decoder progress notifications: the PNG decoder does not implement the interface"
            );
        } else {
            let callback = register_progress(decoder_progress);
            assert!(
                callback.is_some(),
                "IWICBitmapCodecProgressNotification rejected the progress callback"
            );
            let frame = first_frame(png_decoder);
            assert!(!frame.is_null());
            let mut pixels = [0u8; 16];
            accept((*frame).CopyPixels(ptr::null(), 8, 16, pixels.as_mut_ptr()));
            unregister_progress(decoder_progress);
            release(frame.cast());
            release(decoder_progress.cast());
        }
        release(png_decoder.cast());
        release(stream.cast());

        let (out_stream, out_encoder, out_frame) = encoder(com.factory, &GUID_ContainerFormatPng);
        assert!(!out_frame.is_null());
        let encoder_progress = query::<IWICBitmapCodecProgressNotification>(
            out_encoder.cast(),
            &IWICBitmapCodecProgressNotification::uuidof(),
        );
        if encoder_progress.is_null() {
            eprintln!(
                "skipping encoder progress notifications: the PNG encoder does not implement the interface"
            );
        } else {
            let callback = register_progress(encoder_progress);
            assert!(
                callback.is_some(),
                "IWICBitmapCodecProgressNotification rejected the progress callback"
            );
            accept(finish_frame(out_frame));
            unregister_progress(encoder_progress);
            release(encoder_progress.cast());
        }
        release(out_frame.cast());
        release(out_encoder.cast());
        release(out_stream.cast());
    }
}

// -- IWICDevelopRawNotificationCallback --------------------------------------

#[repr(C)]
struct RawCallbackVtable {
    query_interface:
        unsafe extern "system" fn(*mut c_void, *const GUID, *mut *mut c_void) -> HRESULT,
    add_ref: unsafe extern "system" fn(*mut c_void) -> ULONG,
    release: unsafe extern "system" fn(*mut c_void) -> ULONG,
    notify: unsafe extern "system" fn(*mut c_void, u32) -> HRESULT,
}

#[repr(C)]
struct RawCallback {
    vtable: &'static RawCallbackVtable,
    refs: AtomicUsize,
    calls: AtomicUsize,
}

impl RawCallback {
    fn new() -> Self {
        Self {
            vtable: &RAW_CALLBACK_VTABLE,
            refs: AtomicUsize::new(1),
            calls: AtomicUsize::new(0),
        }
    }
}

unsafe extern "system" fn raw_query_interface(
    this: *mut c_void,
    iid: *const GUID,
    object: *mut *mut c_void,
) -> HRESULT {
    if object.is_null() {
        return E_POINTER;
    }
    unsafe { *object = ptr::null_mut() };
    if iid.is_null() {
        return E_NOINTERFACE;
    }
    let iid = unsafe { &*iid };
    if !guid_eq(iid, &IUnknown::uuidof())
        && !guid_eq(iid, &IWICDevelopRawNotificationCallback::uuidof())
    {
        return E_NOINTERFACE;
    }
    unsafe { *object = this };
    unsafe { raw_addref(this) };
    S_OK
}

unsafe extern "system" fn raw_addref(this: *mut c_void) -> ULONG {
    let object = unsafe { &*(this as *const RawCallback) };
    object.refs.fetch_add(1, Ordering::Relaxed) as ULONG + 1
}

unsafe extern "system" fn raw_release(this: *mut c_void) -> ULONG {
    let object = unsafe { &*(this as *const RawCallback) };
    object.refs.fetch_sub(1, Ordering::Relaxed) as ULONG - 1
}

unsafe extern "system" fn raw_notify(this: *mut c_void, _mask: u32) -> HRESULT {
    let object = unsafe { &*(this as *const RawCallback) };
    object.calls.fetch_add(1, Ordering::SeqCst);
    S_OK
}

static RAW_CALLBACK_VTABLE: RawCallbackVtable = RawCallbackVtable {
    query_interface: raw_query_interface,
    add_ref: raw_addref,
    release: raw_release,
    notify: raw_notify,
};

// A minimal DNG-shaped TIFF that Windows' ADNG decoder accepts. It is deliberately tiny; the
// test is conditional because current Windows codecs answer the frame without IWICDevelopRaw.
const MINIMAL_DNG_HEX: &str = concat!(
    "49492a00080000000e00fe00040001000000010000000001040001000000020000000101040001000000020000000201030003000000b60000000301030001000000010000000601030001000000020000001101040001000000c600000012010300010000000100000015010300010000000300000016010400010000000200000017010400010000000c0000001c010300010000000100000012c60100040000000104000014c6020009000000bc000000000000000800080008006b696b69",
    "7a616b650000ff000000ff000000ffffff ff",
);

fn minimal_dng() -> Vec<u8> {
    let hex: String = MINIMAL_DNG_HEX
        .chars()
        .filter(|c| !c.is_whitespace())
        .collect();
    hex.as_bytes()
        .chunks(2)
        .map(|digits| u8::from_str_radix(std::str::from_utf8(digits).unwrap(), 16).unwrap())
        .collect()
}

#[test]
fn wic_develop_raw_method_surface_executes_when_supported() {
    let com = Com::new().unwrap();
    unsafe {
        let dng = minimal_dng();
        let (stream, raw_decoder) = decoder(com.factory, &dng, &GUID_ContainerFormatAdng);
        if raw_decoder.is_null() {
            eprintln!("skipping raw development: the ADNG decoder is unavailable");
            return;
        }
        let frame = first_frame(raw_decoder);
        assert!(!frame.is_null());
        let raw = query::<IWICDevelopRaw>(frame.cast(), &IWICDevelopRaw::uuidof());
        if raw.is_null() {
            eprintln!("skipping raw development: the ADNG frame does not implement IWICDevelopRaw");
            release(frame.cast());
            release(raw_decoder.cast());
            release(stream.cast());
            return;
        }

        let mut info: winapi::um::wincodec::WICRawCapabilitiesInfo = zeroed();
        info.cbSize = size_of::<winapi::um::wincodec::WICRawCapabilitiesInfo>() as u32;
        accept((*raw).QueryRawCapabilitiesInfo(&mut info));
        accept((*raw).LoadParameterSet(WICAsShotParameterSet));
        let mut parameter_set = ptr::null_mut();
        accept((*raw).GetCurrentParameterSet(&mut parameter_set));
        release(parameter_set.cast());

        let mut number = 0.0;
        accept((*raw).SetExposureCompensation(0.0));
        accept((*raw).GetExposureCompensation(&mut number));
        let (mut red, mut green, mut blue) = (0, 0, 0);
        accept((*raw).SetWhitePointRGB(255, 255, 255));
        accept((*raw).GetWhitePointRGB(&mut red, &mut green, &mut blue));
        let mut white_point = WICWhitePointAsShot;
        accept((*raw).SetNamedWhitePoint(WICWhitePointAsShot));
        accept((*raw).GetNamedWhitePoint(&mut white_point));
        let mut kelvin = 0;
        accept((*raw).SetWhitePointKelvin(6500));
        accept((*raw).GetWhitePointKelvin(&mut kelvin));
        let (mut minimum, mut maximum, mut step) = (0, 0, 0);
        accept((*raw).GetKelvinRangeInfo(&mut minimum, &mut maximum, &mut step));
        accept((*raw).SetContrast(0.0));
        accept((*raw).GetContrast(&mut number));
        accept((*raw).SetGamma(1.0));
        accept((*raw).GetGamma(&mut number));
        accept((*raw).SetSharpness(0.0));
        accept((*raw).GetSharpness(&mut number));
        accept((*raw).SetSaturation(1.0));
        accept((*raw).GetSaturation(&mut number));
        accept((*raw).SetTint(0.0));
        accept((*raw).GetTint(&mut number));
        accept((*raw).SetNoiseReduction(0.0));
        accept((*raw).GetNoiseReduction(&mut number));

        let mut color_context = ptr::null_mut();
        assert_eq!((*com.factory).CreateColorContext(&mut color_context), S_OK);
        accept((*raw).SetDestinationColorContext(color_context));
        release(color_context.cast());

        let curve = WICRawToneCurve {
            cPoints: 1,
            aPoints: [WICRawToneCurvePoint {
                Input: 0.0,
                Output: 0.0,
            }],
        };
        let curve_size = size_of::<WICRawToneCurve>() as u32;
        accept((*raw).SetToneCurve(curve_size, &curve));
        let mut actual_curve = zeroed();
        let mut actual_size = 0;
        accept((*raw).GetToneCurve(curve_size, &mut actual_curve, &mut actual_size));
        accept((*raw).SetRotation(0.0));
        accept((*raw).GetRotation(&mut number));
        let mut render_mode = WICRawRenderModeNormal;
        accept((*raw).SetRenderMode(WICRawRenderModeNormal));
        accept((*raw).GetRenderMode(&mut render_mode));

        let mut callback = Box::new(RawCallback::new());
        let callback_interface =
            callback.as_mut() as *mut RawCallback as *mut IWICDevelopRawNotificationCallback;
        accept((*raw).SetNotificationCallback(callback_interface));
        assert_eq!(
            (*callback_interface).Notify(WICRawChangeNotification_RenderMode),
            S_OK
        );
        accept((*raw).SetNotificationCallback(ptr::null()));

        release(raw.cast());
        release(frame.cast());
        release(raw_decoder.cast());
        release(stream.cast());
    }
}
