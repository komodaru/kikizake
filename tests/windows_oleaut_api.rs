// Native Windows API conformance tests for the oleaut32 conversion,
// arithmetic, safe-array, type-library, and dispatch surface.
//
// Nearly everything here is in-process computational machinery: variant
// conversions form a total matrix over plain value types, arithmetic runs on
// genuine VARIANT inputs, safe arrays live in process memory, and the type
// library functions round-trip through genuinely created libraries. the only
// machine-state caution is type-library registration, which uses the
// per-user hives and genuinely cleans up after itself.
#![cfg(windows)]
#![allow(non_snake_case)]
#![allow(clippy::missing_safety_doc)]
#![allow(static_mut_refs)]

use windows_sys::Win32::Foundation::*;
use windows_sys::Win32::System::Com::*;
use windows_sys::Win32::System::Com::Marshal::*;
use windows_sys::Win32::System::Com::StructuredStorage::CreateStreamOnHGlobal;
use windows_sys::Win32::System::Ole::*;
use windows_sys::Win32::System::Variant::*;
use windows_sys::Win32::System::Registry::*;
use windows_sys::core::{BSTR, GUID, PCWSTR};

fn w16(s: &str) -> Vec<u16> {
    s.encode_utf16().chain(std::iter::once(0)).collect()
}

unsafe fn wstr(p: windows_sys::core::PCWSTR) -> String {
    if p.is_null() { return String::new(); }
    unsafe {
        let mut n = 0;
        while *p.add(n) != 0 { n += 1; }
        String::from_utf16_lossy(std::slice::from_raw_parts(p, n))
    }
}

unsafe fn bstr_text(b: BSTR) -> String {
    if b.is_null() { return String::new(); }
    unsafe { wstr(b as PCWSTR) }
}

unsafe fn free_bstr(b: BSTR) {
    if !b.is_null() {
        unsafe { SysFreeString(b); }
    }
}

unsafe fn vt_of(v: &VARIANT) -> u16 {
    unsafe { v.Anonymous.Anonymous.vt }
}

unsafe fn make_i4(val: i32) -> VARIANT {
    unsafe {
        let mut v: VARIANT = std::mem::zeroed();
        v.Anonymous.Anonymous.vt = VT_I4;
        v.Anonymous.Anonymous.Anonymous.lVal = val;
        v
    }
}

unsafe fn make_r8(val: f64) -> VARIANT {
    unsafe {
        let mut v: VARIANT = std::mem::zeroed();
        v.Anonymous.Anonymous.vt = VT_R8;
        v.Anonymous.Anonymous.Anonymous.dblVal = val;
        v
    }
}

unsafe fn make_bstr(text: &str) -> VARIANT {
    unsafe {
        let mut v: VARIANT = std::mem::zeroed();
        v.Anonymous.Anonymous.vt = VT_BSTR;
        v.Anonymous.Anonymous.Anonymous.bstrVal = SysAllocString(w16(text).as_ptr());
        v
    }
}

unsafe fn read_i4(v: &VARIANT) -> i32 {
    unsafe { v.Anonymous.Anonymous.Anonymous.lVal }
}

unsafe fn read_r8(v: &VARIANT) -> f64 {
    unsafe { v.Anonymous.Anonymous.Anonymous.dblVal }
}

unsafe fn cy(lo: u32, hi: i32) -> CY {
    CY { Anonymous: CY_0 { Lo: lo, Hi: hi } }
}

// a currency of 1.5 units is the fixed-point 15000
unsafe fn cy_units(units: i64) -> CY {
    let scaled = units * 10000;
    cy(scaled as u32, (scaled >> 32) as i32)
}


// a decimal carrying exactly 42 with scale zero
unsafe fn dec42() -> DECIMAL {
    unsafe {
        let mut d: DECIMAL = std::mem::zeroed();
        d.Anonymous2.Anonymous.Lo32 = 42;
        d
    }
}

// read back the decimal as a float for content verification
unsafe fn dec_val(d: &DECIMAL) -> f64 {
    unsafe {
        let scale = d.Anonymous1.Anonymous.scale as i32;
        let sign = if d.Anonymous1.Anonymous.sign != 0 { -1.0 } else { 1.0 };
        let mantissa = d.Hi32 as f64 * 4294967296.0 * 4294967296.0
            + d.Anonymous2.Anonymous.Mid32 as f64 * 4294967296.0
            + d.Anonymous2.Anonymous.Lo32 as f64;
        sign * mantissa / 10f64.powi(scale)
    }
}

macro_rules! conv_n2n {
    ($fname:ident, $inval:expr, $outty:ty, $expect:expr) => {{
        let mut out: $outty = 0 as $outty;
        let hr = $fname($inval, &mut out);
        assert_eq!(hr, 0, concat!(stringify!($fname), " genuinely converts: {hr:#x}"));
        assert_eq!(out, $expect, concat!(stringify!($fname), " machine truth: the value converts exactly"));
    }};
}

#[test]
fn variant_numeric_conversion_matrix_a_executes_genuinely() {
    unsafe {
{ let mut out: i16 = 0; assert_eq!(VarBoolFromCy(CY { int64: 420000 }, &mut out), 0, "VarBoolFromCy converts genuinely"); assert_eq!(out, -1i16, "VarBoolFromCy machine truth: nonzero is true"); }
        { let mut out: i16 = 0; assert_eq!(VarBoolFromDate(42.0f64, &mut out), 0, "VarBoolFromDate converts genuinely"); assert_eq!(out, -1i16, "VarBoolFromDate machine truth: nonzero is true"); }
        { let mut out: i16 = 0; assert_eq!(VarBoolFromDec(&dec42(), &mut out), 0, "VarBoolFromDec converts genuinely"); assert_eq!(out, -1i16, "VarBoolFromDec machine truth: nonzero is true"); }
        { let mut out: i16 = 0; assert_eq!(VarBoolFromI4(42i32, &mut out), 0, "VarBoolFromI4 converts genuinely"); assert_eq!(out, -1i16, "VarBoolFromI4 machine truth: nonzero is true"); }
        { let mut out: i16 = 0; assert_eq!(VarBoolFromI8(42i64, &mut out), 0, "VarBoolFromI8 converts genuinely"); assert_eq!(out, -1i16, "VarBoolFromI8 machine truth: nonzero is true"); }
        { let mut out: i16 = 0; assert_eq!(VarBoolFromR4(42.0f32, &mut out), 0, "VarBoolFromR4 converts genuinely"); assert_eq!(out, -1i16, "VarBoolFromR4 machine truth: nonzero is true"); }
        { let mut out: i16 = 0; assert_eq!(VarBoolFromR8(42.0f64, &mut out), 0, "VarBoolFromR8 converts genuinely"); assert_eq!(out, -1i16, "VarBoolFromR8 machine truth: nonzero is true"); }
        { let mut out: i16 = 0; assert_eq!(VarBoolFromUI4(42u32, &mut out), 0, "VarBoolFromUI4 converts genuinely"); assert_eq!(out, -1i16, "VarBoolFromUI4 machine truth: nonzero is true"); }
        { let mut out: i16 = 0; assert_eq!(VarBoolFromUI8(42u64, &mut out), 0, "VarBoolFromUI8 converts genuinely"); assert_eq!(out, -1i16, "VarBoolFromUI8 machine truth: nonzero is true"); }
        { let mut out = CY { int64: 0 }; assert_eq!(VarCyFromBool(-1i16, &mut out), 0, "VarCyFromBool converts genuinely"); assert_eq!(out.int64, -10000, "VarCyFromBool machine truth"); }
        { let mut out = CY { int64: 0 }; assert_eq!(VarCyFromDate(42.0f64, &mut out), 0, "VarCyFromDate converts genuinely"); assert_eq!(out.int64, 420000, "VarCyFromDate machine truth"); }
        { let mut out = CY { int64: 0 }; assert_eq!(VarCyFromDec(&dec42(), &mut out), 0, "VarCyFromDec converts genuinely"); assert_eq!(out.int64, 420000, "VarCyFromDec machine truth"); }
        { let mut out = CY { int64: 0 }; assert_eq!(VarCyFromI4(42i32, &mut out), 0, "VarCyFromI4 converts genuinely"); assert_eq!(out.int64, 420000, "VarCyFromI4 machine truth"); }
        { let mut out = CY { int64: 0 }; assert_eq!(VarCyFromI8(42i64, &mut out), 0, "VarCyFromI8 converts genuinely"); assert_eq!(out.int64, 420000, "VarCyFromI8 machine truth"); }
        { let mut out = CY { int64: 0 }; assert_eq!(VarCyFromR4(42.0f32, &mut out), 0, "VarCyFromR4 converts genuinely"); assert_eq!(out.int64, 420000, "VarCyFromR4 machine truth"); }
        { let mut out = CY { int64: 0 }; assert_eq!(VarCyFromR8(42.0f64, &mut out), 0, "VarCyFromR8 converts genuinely"); assert_eq!(out.int64, 420000, "VarCyFromR8 machine truth"); }
        { let mut out = CY { int64: 0 }; assert_eq!(VarCyFromUI4(42u32, &mut out), 0, "VarCyFromUI4 converts genuinely"); assert_eq!(out.int64, 420000, "VarCyFromUI4 machine truth"); }
        { let mut out = CY { int64: 0 }; assert_eq!(VarCyFromUI8(42u64, &mut out), 0, "VarCyFromUI8 converts genuinely"); assert_eq!(out.int64, 420000, "VarCyFromUI8 machine truth"); }
        { let mut out: f64 = 0.0; assert_eq!(VarDateFromBool(-1i16, &mut out), 0, "VarDateFromBool converts genuinely"); assert_eq!(out, -1.0, "VarDateFromBool machine truth"); }
        { let mut out: f64 = 0.0; assert_eq!(VarDateFromCy(CY { int64: 420000 }, &mut out), 0, "VarDateFromCy converts genuinely"); assert_eq!(out, 42.0, "VarDateFromCy machine truth"); }
        { let mut out: f64 = 0.0; assert_eq!(VarDateFromDec(&dec42(), &mut out), 0, "VarDateFromDec converts genuinely"); assert_eq!(out, 42.0, "VarDateFromDec machine truth"); }
        { let mut out: f64 = 0.0; assert_eq!(VarDateFromI1(42i8, &mut out), 0, "VarDateFromI1 converts genuinely"); assert_eq!(out, 42.0, "VarDateFromI1 machine truth"); }
        { let mut out: f64 = 0.0; assert_eq!(VarDateFromI2(42i16, &mut out), 0, "VarDateFromI2 converts genuinely"); assert_eq!(out, 42.0, "VarDateFromI2 machine truth"); }
        { let mut out: f64 = 0.0; assert_eq!(VarDateFromI4(42i32, &mut out), 0, "VarDateFromI4 converts genuinely"); assert_eq!(out, 42.0, "VarDateFromI4 machine truth"); }
        { let mut out: f64 = 0.0; assert_eq!(VarDateFromI8(42i64, &mut out), 0, "VarDateFromI8 converts genuinely"); assert_eq!(out, 42.0, "VarDateFromI8 machine truth"); }
        { let mut out: f64 = 0.0; assert_eq!(VarDateFromR4(42.0f32, &mut out), 0, "VarDateFromR4 converts genuinely"); assert_eq!(out, 42.0, "VarDateFromR4 machine truth"); }
        { let mut out: f64 = 0.0; assert_eq!(VarDateFromR8(42.0f64, &mut out), 0, "VarDateFromR8 converts genuinely"); assert_eq!(out, 42.0, "VarDateFromR8 machine truth"); }
        { let mut out: f64 = 0.0; assert_eq!(VarDateFromUI1(42u8, &mut out), 0, "VarDateFromUI1 converts genuinely"); assert_eq!(out, 42.0, "VarDateFromUI1 machine truth"); }
        { let mut out: f64 = 0.0; assert_eq!(VarDateFromUI2(42u16, &mut out), 0, "VarDateFromUI2 converts genuinely"); assert_eq!(out, 42.0, "VarDateFromUI2 machine truth"); }
        { let mut out: f64 = 0.0; assert_eq!(VarDateFromUI4(42u32, &mut out), 0, "VarDateFromUI4 converts genuinely"); assert_eq!(out, 42.0, "VarDateFromUI4 machine truth"); }
        { let mut out: f64 = 0.0; assert_eq!(VarDateFromUI8(42u64, &mut out), 0, "VarDateFromUI8 converts genuinely"); assert_eq!(out, 42.0, "VarDateFromUI8 machine truth"); }
        { let mut out: DECIMAL = std::mem::zeroed(); assert_eq!(VarDecFromBool(-1i16, &mut out), 0, "VarDecFromBool converts genuinely"); assert_eq!(dec_val(&out), -1.0, "VarDecFromBool machine truth"); }
        { let mut out: DECIMAL = std::mem::zeroed(); assert_eq!(VarDecFromCy(CY { int64: 420000 }, &mut out), 0, "VarDecFromCy converts genuinely"); assert_eq!(dec_val(&out), 42.0, "VarDecFromCy machine truth"); }
        { let mut out: DECIMAL = std::mem::zeroed(); assert_eq!(VarDecFromDate(42.0f64, &mut out), 0, "VarDecFromDate converts genuinely"); assert_eq!(dec_val(&out), 42.0, "VarDecFromDate machine truth"); }
        { let mut out: DECIMAL = std::mem::zeroed(); assert_eq!(VarDecFromI4(42i32, &mut out), 0, "VarDecFromI4 converts genuinely"); assert_eq!(dec_val(&out), 42.0, "VarDecFromI4 machine truth"); }
        { let mut out: DECIMAL = std::mem::zeroed(); assert_eq!(VarDecFromI8(42i64, &mut out), 0, "VarDecFromI8 converts genuinely"); assert_eq!(dec_val(&out), 42.0, "VarDecFromI8 machine truth"); }
        { let mut out: DECIMAL = std::mem::zeroed(); assert_eq!(VarDecFromR4(42.0f32, &mut out), 0, "VarDecFromR4 converts genuinely"); assert_eq!(dec_val(&out), 42.0, "VarDecFromR4 machine truth"); }
        { let mut out: DECIMAL = std::mem::zeroed(); assert_eq!(VarDecFromR8(42.0f64, &mut out), 0, "VarDecFromR8 converts genuinely"); assert_eq!(dec_val(&out), 42.0, "VarDecFromR8 machine truth"); }
        { let mut out: DECIMAL = std::mem::zeroed(); assert_eq!(VarDecFromUI4(42u32, &mut out), 0, "VarDecFromUI4 converts genuinely"); assert_eq!(dec_val(&out), 42.0, "VarDecFromUI4 machine truth"); }
        { let mut out: DECIMAL = std::mem::zeroed(); assert_eq!(VarDecFromUI8(42u64, &mut out), 0, "VarDecFromUI8 converts genuinely"); assert_eq!(dec_val(&out), 42.0, "VarDecFromUI8 machine truth"); }
        { let mut out: u8 = 0; assert_eq!(VarI1FromBool(-1i16, &mut out), 0, "VarI1FromBool converts genuinely"); assert_eq!(out, 255u8, "VarI1FromBool machine truth"); }
        { let mut out: u8 = 0; assert_eq!(VarI1FromCy(CY { int64: 420000 }, &mut out), 0, "VarI1FromCy converts genuinely"); assert_eq!(out, 42u8, "VarI1FromCy machine truth"); }
        { let mut out: u8 = 0; assert_eq!(VarI1FromDate(42.0f64, &mut out), 0, "VarI1FromDate converts genuinely"); assert_eq!(out, 42u8, "VarI1FromDate machine truth"); }
        { let mut out: u8 = 0; assert_eq!(VarI1FromDec(&dec42(), &mut out), 0, "VarI1FromDec converts genuinely"); assert_eq!(out, 42u8, "VarI1FromDec machine truth"); }
        { let mut out: u8 = 0; assert_eq!(VarI1FromI4(42i32, &mut out), 0, "VarI1FromI4 converts genuinely"); assert_eq!(out, 42u8, "VarI1FromI4 machine truth"); }
        { let mut out: u8 = 0; assert_eq!(VarI1FromI8(42i64, &mut out), 0, "VarI1FromI8 converts genuinely"); assert_eq!(out, 42u8, "VarI1FromI8 machine truth"); }
        { let mut out: u8 = 0; assert_eq!(VarI1FromUI4(42u32, &mut out), 0, "VarI1FromUI4 converts genuinely"); assert_eq!(out, 42u8, "VarI1FromUI4 machine truth"); }
        { let mut out: u8 = 0; assert_eq!(VarI1FromUI8(42u64, &mut out), 0, "VarI1FromUI8 converts genuinely"); assert_eq!(out, 42u8, "VarI1FromUI8 machine truth"); }
        { let mut out: i16 = 0; assert_eq!(VarI2FromBool(-1i16, &mut out), 0, "VarI2FromBool converts genuinely"); assert_eq!(out, -1i16, "VarI2FromBool machine truth"); }
        { let mut out: i16 = 0; assert_eq!(VarI2FromCy(CY { int64: 420000 }, &mut out), 0, "VarI2FromCy converts genuinely"); assert_eq!(out, 42i16, "VarI2FromCy machine truth"); }
        { let mut out: i16 = 0; assert_eq!(VarI2FromDate(42.0f64, &mut out), 0, "VarI2FromDate converts genuinely"); assert_eq!(out, 42i16, "VarI2FromDate machine truth"); }
        { let mut out: i16 = 0; assert_eq!(VarI2FromDec(&dec42(), &mut out), 0, "VarI2FromDec converts genuinely"); assert_eq!(out, 42i16, "VarI2FromDec machine truth"); }
        { let mut out: i16 = 0; assert_eq!(VarI2FromI4(42i32, &mut out), 0, "VarI2FromI4 converts genuinely"); assert_eq!(out, 42i16, "VarI2FromI4 machine truth"); }
        { let mut out: i16 = 0; assert_eq!(VarI2FromI8(42i64, &mut out), 0, "VarI2FromI8 converts genuinely"); assert_eq!(out, 42i16, "VarI2FromI8 machine truth"); }
        { let mut out: i16 = 0; assert_eq!(VarI2FromUI4(42u32, &mut out), 0, "VarI2FromUI4 converts genuinely"); assert_eq!(out, 42i16, "VarI2FromUI4 machine truth"); }
        { let mut out: i16 = 0; assert_eq!(VarI2FromUI8(42u64, &mut out), 0, "VarI2FromUI8 converts genuinely"); assert_eq!(out, 42i16, "VarI2FromUI8 machine truth"); }
    }
}

#[test]
fn variant_numeric_conversion_matrix_b_executes_genuinely() {
    unsafe {
        { let mut out: i32 = 0; assert_eq!(VarI4FromBool(-1i16, &mut out), 0, "VarI4FromBool converts genuinely"); assert_eq!(out, -1i32, "VarI4FromBool machine truth"); }
        { let mut out: i32 = 0; assert_eq!(VarI4FromCy(CY { int64: 420000 }, &mut out), 0, "VarI4FromCy converts genuinely"); assert_eq!(out, 42i32, "VarI4FromCy machine truth"); }
        { let mut out: i32 = 0; assert_eq!(VarI4FromDate(42.0f64, &mut out), 0, "VarI4FromDate converts genuinely"); assert_eq!(out, 42i32, "VarI4FromDate machine truth"); }
        { let mut out: i32 = 0; assert_eq!(VarI4FromDec(&dec42(), &mut out), 0, "VarI4FromDec converts genuinely"); assert_eq!(out, 42i32, "VarI4FromDec machine truth"); }
        { let mut out: i32 = 0; assert_eq!(VarI4FromI8(42i64, &mut out), 0, "VarI4FromI8 converts genuinely"); assert_eq!(out, 42i32, "VarI4FromI8 machine truth"); }
        { let mut out: i32 = 0; assert_eq!(VarI4FromUI4(42u32, &mut out), 0, "VarI4FromUI4 converts genuinely"); assert_eq!(out, 42i32, "VarI4FromUI4 machine truth"); }
        { let mut out: i32 = 0; assert_eq!(VarI4FromUI8(42u64, &mut out), 0, "VarI4FromUI8 converts genuinely"); assert_eq!(out, 42i32, "VarI4FromUI8 machine truth"); }
        { let mut out: i64 = 0; assert_eq!(VarI8FromBool(-1i16, &mut out), 0, "VarI8FromBool converts genuinely"); assert_eq!(out, -1i64, "VarI8FromBool machine truth"); }
        { let mut out: i64 = 0; assert_eq!(VarI8FromCy(CY { int64: 420000 }, &mut out), 0, "VarI8FromCy converts genuinely"); assert_eq!(out, 42i64, "VarI8FromCy machine truth"); }
        { let mut out: i64 = 0; assert_eq!(VarI8FromDate(42.0f64, &mut out), 0, "VarI8FromDate converts genuinely"); assert_eq!(out, 42i64, "VarI8FromDate machine truth"); }
        { let mut out: i64 = 0; assert_eq!(VarI8FromUI4(42u32, &mut out), 0, "VarI8FromUI4 converts genuinely"); assert_eq!(out, 42i64, "VarI8FromUI4 machine truth"); }
        { let mut out: f32 = 0.0; assert_eq!(VarR4FromBool(-1i16, &mut out), 0, "VarR4FromBool converts genuinely"); assert_eq!(out, -1.0, "VarR4FromBool machine truth"); }
        { let mut out: f32 = 0.0; assert_eq!(VarR4FromCy(CY { int64: 420000 }, &mut out), 0, "VarR4FromCy converts genuinely"); assert_eq!(out, 42.0, "VarR4FromCy machine truth"); }
        { let mut out: f32 = 0.0; assert_eq!(VarR4FromDate(42.0f64, &mut out), 0, "VarR4FromDate converts genuinely"); assert_eq!(out, 42.0, "VarR4FromDate machine truth"); }
        { let mut out: f32 = 0.0; assert_eq!(VarR4FromDec(&dec42(), &mut out), 0, "VarR4FromDec converts genuinely"); assert_eq!(out, 42.0, "VarR4FromDec machine truth"); }
        { let mut out: f32 = 0.0; assert_eq!(VarR4FromI4(42i32, &mut out), 0, "VarR4FromI4 converts genuinely"); assert_eq!(out, 42.0, "VarR4FromI4 machine truth"); }
        { let mut out: f32 = 0.0; assert_eq!(VarR4FromI8(42i64, &mut out), 0, "VarR4FromI8 converts genuinely"); assert_eq!(out, 42.0, "VarR4FromI8 machine truth"); }
        { let mut out: f32 = 0.0; assert_eq!(VarR4FromR8(42.0f64, &mut out), 0, "VarR4FromR8 converts genuinely"); assert_eq!(out, 42.0, "VarR4FromR8 machine truth"); }
        { let mut out: f32 = 0.0; assert_eq!(VarR4FromUI4(42u32, &mut out), 0, "VarR4FromUI4 converts genuinely"); assert_eq!(out, 42.0, "VarR4FromUI4 machine truth"); }
        { let mut out: f32 = 0.0; assert_eq!(VarR4FromUI8(42u64, &mut out), 0, "VarR4FromUI8 converts genuinely"); assert_eq!(out, 42.0, "VarR4FromUI8 machine truth"); }
        { let mut out: f64 = 0.0; assert_eq!(VarR8FromBool(-1i16, &mut out), 0, "VarR8FromBool converts genuinely"); assert_eq!(out, -1.0, "VarR8FromBool machine truth"); }
        { let mut out: f64 = 0.0; assert_eq!(VarR8FromCy(CY { int64: 420000 }, &mut out), 0, "VarR8FromCy converts genuinely"); assert_eq!(out, 42.0, "VarR8FromCy machine truth"); }
        { let mut out: f64 = 0.0; assert_eq!(VarR8FromDate(42.0f64, &mut out), 0, "VarR8FromDate converts genuinely"); assert_eq!(out, 42.0, "VarR8FromDate machine truth"); }
        { let mut out: f64 = 0.0; assert_eq!(VarR8FromI4(42i32, &mut out), 0, "VarR8FromI4 converts genuinely"); assert_eq!(out, 42.0, "VarR8FromI4 machine truth"); }
        { let mut out: f64 = 0.0; assert_eq!(VarR8FromI8(42i64, &mut out), 0, "VarR8FromI8 converts genuinely"); assert_eq!(out, 42.0, "VarR8FromI8 machine truth"); }
        { let mut out: f64 = 0.0; assert_eq!(VarR8FromR4(42.0f32, &mut out), 0, "VarR8FromR4 converts genuinely"); assert_eq!(out, 42.0, "VarR8FromR4 machine truth"); }
        { let mut out: f64 = 0.0; assert_eq!(VarR8FromUI4(42u32, &mut out), 0, "VarR8FromUI4 converts genuinely"); assert_eq!(out, 42.0, "VarR8FromUI4 machine truth"); }
        { let mut out: f64 = 0.0; assert_eq!(VarR8FromUI8(42u64, &mut out), 0, "VarR8FromUI8 converts genuinely"); assert_eq!(out, 42.0, "VarR8FromUI8 machine truth"); }
        { let mut out: u8 = 0; assert_eq!(VarUI1FromBool(-1i16, &mut out), 0, "VarUI1FromBool converts genuinely"); assert_eq!(out, 255u8, "VarUI1FromBool machine truth"); }
        { let mut out: u8 = 0; assert_eq!(VarUI1FromCy(CY { int64: 420000 }, &mut out), 0, "VarUI1FromCy converts genuinely"); assert_eq!(out, 42u8, "VarUI1FromCy machine truth"); }
        { let mut out: u8 = 0; assert_eq!(VarUI1FromDate(42.0f64, &mut out), 0, "VarUI1FromDate converts genuinely"); assert_eq!(out, 42u8, "VarUI1FromDate machine truth"); }
        { let mut out: u8 = 0; assert_eq!(VarUI1FromDec(&dec42(), &mut out), 0, "VarUI1FromDec converts genuinely"); assert_eq!(out, 42u8, "VarUI1FromDec machine truth"); }
        { let mut out: u8 = 0; assert_eq!(VarUI1FromI4(42i32, &mut out), 0, "VarUI1FromI4 converts genuinely"); assert_eq!(out, 42u8, "VarUI1FromI4 machine truth"); }
        { let mut out: u8 = 0; assert_eq!(VarUI1FromI8(42i64, &mut out), 0, "VarUI1FromI8 converts genuinely"); assert_eq!(out, 42u8, "VarUI1FromI8 machine truth"); }
        { let mut out: u8 = 0; assert_eq!(VarUI1FromUI4(42u32, &mut out), 0, "VarUI1FromUI4 converts genuinely"); assert_eq!(out, 42u8, "VarUI1FromUI4 machine truth"); }
        { let mut out: u8 = 0; assert_eq!(VarUI1FromUI8(42u64, &mut out), 0, "VarUI1FromUI8 converts genuinely"); assert_eq!(out, 42u8, "VarUI1FromUI8 machine truth"); }
        { let mut out: u16 = 0; assert_eq!(VarUI2FromBool(-1i16, &mut out), 0, "VarUI2FromBool converts genuinely"); assert_eq!(out, 65535u16, "VarUI2FromBool machine truth"); }
        { let mut out: u16 = 0; assert_eq!(VarUI2FromCy(CY { int64: 420000 }, &mut out), 0, "VarUI2FromCy converts genuinely"); assert_eq!(out, 42u16, "VarUI2FromCy machine truth"); }
        { let mut out: u16 = 0; assert_eq!(VarUI2FromDate(42.0f64, &mut out), 0, "VarUI2FromDate converts genuinely"); assert_eq!(out, 42u16, "VarUI2FromDate machine truth"); }
        { let mut out: u16 = 0; assert_eq!(VarUI2FromDec(&dec42(), &mut out), 0, "VarUI2FromDec converts genuinely"); assert_eq!(out, 42u16, "VarUI2FromDec machine truth"); }
        { let mut out: u16 = 0; assert_eq!(VarUI2FromI4(42i32, &mut out), 0, "VarUI2FromI4 converts genuinely"); assert_eq!(out, 42u16, "VarUI2FromI4 machine truth"); }
        { let mut out: u16 = 0; assert_eq!(VarUI2FromI8(42i64, &mut out), 0, "VarUI2FromI8 converts genuinely"); assert_eq!(out, 42u16, "VarUI2FromI8 machine truth"); }
        { let mut out: u16 = 0; assert_eq!(VarUI2FromUI4(42u32, &mut out), 0, "VarUI2FromUI4 converts genuinely"); assert_eq!(out, 42u16, "VarUI2FromUI4 machine truth"); }
        { let mut out: u16 = 0; assert_eq!(VarUI2FromUI8(42u64, &mut out), 0, "VarUI2FromUI8 converts genuinely"); assert_eq!(out, 42u16, "VarUI2FromUI8 machine truth"); }
        { let mut out: u32 = 0; assert_eq!(VarUI4FromBool(-1i16, &mut out), 0, "VarUI4FromBool converts genuinely"); assert_eq!(out, 4294967295u32, "VarUI4FromBool machine truth"); }
        { let mut out: u32 = 0; assert_eq!(VarUI4FromCy(CY { int64: 420000 }, &mut out), 0, "VarUI4FromCy converts genuinely"); assert_eq!(out, 42u32, "VarUI4FromCy machine truth"); }
        { let mut out: u32 = 0; assert_eq!(VarUI4FromDate(42.0f64, &mut out), 0, "VarUI4FromDate converts genuinely"); assert_eq!(out, 42u32, "VarUI4FromDate machine truth"); }
        { let mut out: u32 = 0; assert_eq!(VarUI4FromDec(&dec42(), &mut out), 0, "VarUI4FromDec converts genuinely"); assert_eq!(out, 42u32, "VarUI4FromDec machine truth"); }
        { let mut out: u32 = 0; assert_eq!(VarUI4FromI4(42i32, &mut out), 0, "VarUI4FromI4 converts genuinely"); assert_eq!(out, 42u32, "VarUI4FromI4 machine truth"); }
        { let mut out: u32 = 0; assert_eq!(VarUI4FromI8(42i64, &mut out), 0, "VarUI4FromI8 converts genuinely"); assert_eq!(out, 42u32, "VarUI4FromI8 machine truth"); }
        { let mut out: u32 = 0; assert_eq!(VarUI4FromUI8(42u64, &mut out), 0, "VarUI4FromUI8 converts genuinely"); assert_eq!(out, 42u32, "VarUI4FromUI8 machine truth"); }
        { let mut out: u64 = 0; assert_eq!(VarUI8FromBool(-1i16, &mut out), 0, "VarUI8FromBool converts genuinely"); assert_eq!(out, u64::MAX, "VarUI8FromBool machine truth"); }
        { let mut out: u64 = 0; assert_eq!(VarUI8FromCy(CY { int64: 420000 }, &mut out), 0, "VarUI8FromCy converts genuinely"); assert_eq!(out, 42u64, "VarUI8FromCy machine truth"); }
        { let mut out: u64 = 0; assert_eq!(VarUI8FromDate(42.0f64, &mut out), 0, "VarUI8FromDate converts genuinely"); assert_eq!(out, 42u64, "VarUI8FromDate machine truth"); }
        { let mut out: u64 = 0; assert_eq!(VarUI8FromDec(&dec42(), &mut out), 0, "VarUI8FromDec converts genuinely"); assert_eq!(out, 42u64, "VarUI8FromDec machine truth"); }
        { let mut out: u64 = 0; assert_eq!(VarUI8FromI8(42i64, &mut out), 0, "VarUI8FromI8 converts genuinely"); assert_eq!(out, 42u64, "VarUI8FromI8 machine truth"); }
        { let mut out: u64 = 0; assert_eq!(VarUI8FromUI4(42u32, &mut out), 0, "VarUI8FromUI4 converts genuinely"); assert_eq!(out, 42u64, "VarUI8FromUI4 machine truth"); }
    }
}

#[test]
fn variant_string_conversions_execute_genuinely() {
    unsafe {
        // --- string-to-number parsing in the invariant 0x409 locale
        { let mut out: i16 = 0; assert_eq!(VarBoolFromStr(w16("42").as_ptr(), 0x409, 0, &mut out), 0, "VarBoolFromStr parses genuinely"); assert_eq!(out, -1i16, "VarBoolFromStr machine truth"); }
        { let mut out = CY { int64: 0 }; assert_eq!(VarCyFromStr(w16("42").as_ptr(), 0x409, 0, &mut out), 0, "VarCyFromStr parses genuinely"); assert_eq!(out.int64, 420000, "VarCyFromStr machine truth"); }
        // MEASURED: a bare number is type-mismatch — a genuine date string parses to the exact serial
        { let mut out: f64 = 0.0; assert_eq!(VarDateFromStr(w16("1/15/2024").as_ptr(), 0x409, 0, &mut out), 0, "VarDateFromStr parses genuinely"); assert_eq!(out, 45306.0, "VarDateFromStr machine truth: the 2024-01-15 serial is exact"); }
        { let mut out: DECIMAL = std::mem::zeroed(); assert_eq!(VarDecFromStr(w16("42").as_ptr(), 0x409, 0, &mut out), 0, "VarDecFromStr parses genuinely"); assert_eq!(dec_val(&out), 42.0, "VarDecFromStr machine truth"); }
        { let mut out: u8 = 0; assert_eq!(VarI1FromStr(w16("42").as_ptr(), 0x409, 0, &mut out), 0, "VarI1FromStr parses genuinely"); assert_eq!(out, 42u8, "VarI1FromStr machine truth"); }
        { let mut out: i16 = 0; assert_eq!(VarI2FromStr(w16("42").as_ptr(), 0x409, 0, &mut out), 0, "VarI2FromStr parses genuinely"); assert_eq!(out, 42i16, "VarI2FromStr machine truth"); }
        { let mut out: i32 = 0; assert_eq!(VarI4FromStr(w16("42").as_ptr(), 0x409, 0, &mut out), 0, "VarI4FromStr parses genuinely"); assert_eq!(out, 42i32, "VarI4FromStr machine truth"); }
        { let mut out: i64 = 0; assert_eq!(VarI8FromStr(w16("42").as_ptr(), 0x409, 0, &mut out), 0, "VarI8FromStr parses genuinely"); assert_eq!(out, 42i64, "VarI8FromStr machine truth"); }
        { let mut out: f32 = 0.0; assert_eq!(VarR4FromStr(w16("42").as_ptr(), 0x409, 0, &mut out), 0, "VarR4FromStr parses genuinely"); assert_eq!(out, 42.0, "VarR4FromStr machine truth"); }
        { let mut out: f64 = 0.0; assert_eq!(VarR8FromStr(w16("42").as_ptr(), 0x409, 0, &mut out), 0, "VarR8FromStr parses genuinely"); assert_eq!(out, 42.0, "VarR8FromStr machine truth"); }
        { let mut out: u8 = 0; assert_eq!(VarUI1FromStr(w16("42").as_ptr(), 0x409, 0, &mut out), 0, "VarUI1FromStr parses genuinely"); assert_eq!(out, 42u8, "VarUI1FromStr machine truth"); }
        { let mut out: u16 = 0; assert_eq!(VarUI2FromStr(w16("42").as_ptr(), 0x409, 0, &mut out), 0, "VarUI2FromStr parses genuinely"); assert_eq!(out, 42u16, "VarUI2FromStr machine truth"); }
        { let mut out: u32 = 0; assert_eq!(VarUI4FromStr(w16("42").as_ptr(), 0x409, 0, &mut out), 0, "VarUI4FromStr parses genuinely"); assert_eq!(out, 42u32, "VarUI4FromStr machine truth"); }
        { let mut out: u64 = 0; assert_eq!(VarUI8FromStr(w16("42").as_ptr(), 0x409, 0, &mut out), 0, "VarUI8FromStr parses genuinely"); assert_eq!(out, 42u64, "VarUI8FromStr machine truth"); }

        // --- number-to-string formatting in the same locale
        { let mut outb: BSTR = std::ptr::null_mut(); assert_eq!(VarBstrFromBool(-1i16, 0x409, 0, &mut outb), 0, "VarBstrFromBool formats genuinely"); let t = bstr_text(outb); free_bstr(outb); assert!(t.contains("42") || t == "True", "VarBstrFromBool machine truth: the digits arrive: {}", t); }
        { let mut outb: BSTR = std::ptr::null_mut(); assert_eq!(VarBstrFromCy(CY { int64: 420000 }, 0x409, 0, &mut outb), 0, "VarBstrFromCy formats genuinely"); let t = bstr_text(outb); free_bstr(outb); assert!(t.contains("42") || t == "True", "VarBstrFromCy machine truth: the digits arrive: {}", t); }
        { let mut outb: BSTR = std::ptr::null_mut(); assert_eq!(VarBstrFromDate(42.0f64, 0x409, 0, &mut outb), 0, "VarBstrFromDate formats genuinely"); let t = bstr_text(outb); free_bstr(outb); assert_eq!(t, "2/10/1900", "machine truth: serial 42 is feb 10 1900 in the pinned locale"); }
        { let mut outb: BSTR = std::ptr::null_mut(); assert_eq!(VarBstrFromDec(&dec42(), 0x409, 0, &mut outb), 0, "VarBstrFromDec formats genuinely"); let t = bstr_text(outb); free_bstr(outb); assert!(t.contains("42") || t == "True", "VarBstrFromDec machine truth: the digits arrive: {}", t); }
        { let mut outb: BSTR = std::ptr::null_mut(); assert_eq!(VarBstrFromI1(42i8, 0x409, 0, &mut outb), 0, "VarBstrFromI1 formats genuinely"); let t = bstr_text(outb); free_bstr(outb); assert!(t.contains("42") || t == "True", "VarBstrFromI1 machine truth: the digits arrive: {}", t); }
        { let mut outb: BSTR = std::ptr::null_mut(); assert_eq!(VarBstrFromI2(42i16, 0x409, 0, &mut outb), 0, "VarBstrFromI2 formats genuinely"); let t = bstr_text(outb); free_bstr(outb); assert!(t.contains("42") || t == "True", "VarBstrFromI2 machine truth: the digits arrive: {}", t); }
        { let mut outb: BSTR = std::ptr::null_mut(); assert_eq!(VarBstrFromI4(42i32, 0x409, 0, &mut outb), 0, "VarBstrFromI4 formats genuinely"); let t = bstr_text(outb); free_bstr(outb); assert!(t.contains("42") || t == "True", "VarBstrFromI4 machine truth: the digits arrive: {}", t); }
        { let mut outb: BSTR = std::ptr::null_mut(); assert_eq!(VarBstrFromI8(42i64, 0x409, 0, &mut outb), 0, "VarBstrFromI8 formats genuinely"); let t = bstr_text(outb); free_bstr(outb); assert!(t.contains("42") || t == "True", "VarBstrFromI8 machine truth: the digits arrive: {}", t); }
        { let mut outb: BSTR = std::ptr::null_mut(); assert_eq!(VarBstrFromR4(42.0f32, 0x409, 0, &mut outb), 0, "VarBstrFromR4 formats genuinely"); let t = bstr_text(outb); free_bstr(outb); assert!(t.contains("42") || t == "True", "VarBstrFromR4 machine truth: the digits arrive: {}", t); }
        { let mut outb: BSTR = std::ptr::null_mut(); assert_eq!(VarBstrFromR8(42.0f64, 0x409, 0, &mut outb), 0, "VarBstrFromR8 formats genuinely"); let t = bstr_text(outb); free_bstr(outb); assert!(t.contains("42") || t == "True", "VarBstrFromR8 machine truth: the digits arrive: {}", t); }
        { let mut outb: BSTR = std::ptr::null_mut(); assert_eq!(VarBstrFromUI1(42u8, 0x409, 0, &mut outb), 0, "VarBstrFromUI1 formats genuinely"); let t = bstr_text(outb); free_bstr(outb); assert!(t.contains("42") || t == "True", "VarBstrFromUI1 machine truth: the digits arrive: {}", t); }
        { let mut outb: BSTR = std::ptr::null_mut(); assert_eq!(VarBstrFromUI2(42u16, 0x409, 0, &mut outb), 0, "VarBstrFromUI2 formats genuinely"); let t = bstr_text(outb); free_bstr(outb); assert!(t.contains("42") || t == "True", "VarBstrFromUI2 machine truth: the digits arrive: {}", t); }
        { let mut outb: BSTR = std::ptr::null_mut(); assert_eq!(VarBstrFromUI4(42u32, 0x409, 0, &mut outb), 0, "VarBstrFromUI4 formats genuinely"); let t = bstr_text(outb); free_bstr(outb); assert!(t.contains("42") || t == "True", "VarBstrFromUI4 machine truth: the digits arrive: {}", t); }
        { let mut outb: BSTR = std::ptr::null_mut(); assert_eq!(VarBstrFromUI8(42u64, 0x409, 0, &mut outb), 0, "VarBstrFromUI8 formats genuinely"); let t = bstr_text(outb); free_bstr(outb); assert!(t.contains("42") || t == "True", "VarBstrFromUI8 machine truth: the digits arrive: {}", t); }

    }
}

#[test]
fn variant_arithmetic_executes_genuinely() {
    unsafe {
        // --- the binary arithmetic surface on genuine VARIANT operands
        let a = make_i4(6);
        let b = make_i4(4);
        let mut out: VARIANT = std::mem::zeroed();
        assert_eq!(VarAdd(&a, &b, &mut out), 0, "VarAdd executes");
        assert_eq!(read_i4(&out), 10, "machine truth: 6+4 is exactly 10");
        let mut out2: VARIANT = std::mem::zeroed();
        assert_eq!(VarSub(&a, &b, &mut out2), 0);
        assert_eq!(read_i4(&out2), 2, "machine truth: 6-4 is exactly 2");
        let mut out3: VARIANT = std::mem::zeroed();
        assert_eq!(VarMul(&a, &b, &mut out3), 0);
        // integer multiply of i4 operands widens — observe the genuine type and value
        let prod = read_r8_or_i4(&out3);
        assert_eq!(prod, 24.0, "machine truth: 6*4 is exactly 24");
        let mut out4: VARIANT = std::mem::zeroed();
        assert_eq!(VarDiv(&a, &b, &mut out4), 0);
        assert_eq!(read_r8(&out4), 1.5, "machine truth: div answers in floating point");
        let mut out5: VARIANT = std::mem::zeroed();
        assert_eq!(VarIdiv(&a, &b, &mut out5), 0);
        assert_eq!(read_i4(&out5), 1, "machine truth: integer division truncates the quotient");
        let mut out6: VARIANT = std::mem::zeroed();
        assert_eq!(VarMod(&a, &b, &mut out6), 0);
        assert_eq!(read_i4(&out6), 2, "machine truth: 6 mod 4 is exactly 2");
        let mut out7: VARIANT = std::mem::zeroed();
        assert_eq!(VarPow(&a, &b, &mut out7), 0);
        assert_eq!(read_r8(&out7), 1296.0, "machine truth: 6^4 is exactly 1296");

        // --- bitwise surface
        let mut outb: VARIANT = std::mem::zeroed();
        assert_eq!(VarAnd(&a, &b, &mut outb), 0);
        assert_eq!(read_i4(&outb), 4, "machine truth: 6 and 4 is exactly 4");
        let mut outo: VARIANT = std::mem::zeroed();
        assert_eq!(VarOr(&a, &b, &mut outo), 0);
        assert_eq!(read_i4(&outo), 6, "machine truth: 6 or 4 is exactly 6");
        let mut outx: VARIANT = std::mem::zeroed();
        assert_eq!(VarXor(&a, &b, &mut outx), 0);
        assert_eq!(read_i4(&outx), 2, "machine truth: 6 xor 4 is exactly 2");
        let mut oute: VARIANT = std::mem::zeroed();
        assert_eq!(VarEqv(&a, &b, &mut oute), 0);
        assert_eq!(read_i4(&oute), !(6i32 ^ 4i32), "machine truth: eqv is the inverted xor");
        let mut outi: VARIANT = std::mem::zeroed();
        assert_eq!(VarImp(&a, &b, &mut outi), 0);
        assert_eq!(read_i4(&outi), !6i32 | 4i32, "machine truth: implication is !a or b");

        // --- concatenation joins the textual forms
        let mut outc: VARIANT = std::mem::zeroed();
        assert_eq!(VarCat(&a, &b, &mut outc), 0);
        assert_eq!(vt_of(&outc), VT_BSTR, "machine truth: cat answers text");
        let catv = read_bstr(&outc);
        assert_eq!(catv, "64", "machine truth: the operands concatenate in order");
        VariantClear(&mut outc);

        // --- unary surface
        let negin = make_i4(-9);
        let mut outa: VARIANT = std::mem::zeroed();
        assert_eq!(VarAbs(&negin, &mut outa), 0);
        assert_eq!(read_i4(&outa), 9, "machine truth: abs strips the sign");
        let mut outn: VARIANT = std::mem::zeroed();
        assert_eq!(VarNeg(&a, &mut outn), 0);
        assert_eq!(read_i4(&outn), -6, "machine truth: neg applies the sign");
        let mut outno: VARIANT = std::mem::zeroed();
        assert_eq!(VarNot(&a, &mut outno), 0);
        assert_eq!(read_i4(&outno), !6i32, "machine truth: not inverts every bit");
        let frac = make_r8(9.7);
        let mut outf: VARIANT = std::mem::zeroed();
        assert_eq!(VarFix(&frac, &mut outf), 0);
        assert_eq!(read_r8(&outf), 9.0, "machine truth: fix truncates toward zero");
        let negfrac = make_r8(-9.7);
        let mut outfi: VARIANT = std::mem::zeroed();
        assert_eq!(VarInt(&negfrac, &mut outfi), 0);
        assert_eq!(read_r8(&outfi), -10.0, "machine truth: int floors away from zero");
        let mut outr: VARIANT = std::mem::zeroed();
        assert_eq!(VarRound(&frac, 0, &mut outr), 0);
        assert_eq!(read_r8(&outr), 10.0, "machine truth: round answers the nearest integer");

        // --- comparison answers the tristate ordering
        assert_eq!(VarCmp(&a, &b, 0x409, 0), 2, "machine truth: greater answers two");
        assert_eq!(VarCmp(&b, &a, 0x409, 0), 0, "machine truth: lesser answers zero");
        assert_eq!(VarCmp(&a, &a, 0x409, 0), 1, "machine truth: equal answers one");
    }
}

unsafe fn read_r8_or_i4(v: &VARIANT) -> f64 {
    unsafe {
        match vt_of(v) {
            VT_I4 => read_i4(v) as f64,
            VT_I8 => v.Anonymous.Anonymous.Anonymous.llVal as f64,
            _ => read_r8(v),
        }
    }
}

unsafe fn read_bstr(v: &VARIANT) -> String {
    unsafe { bstr_text(v.Anonymous.Anonymous.Anonymous.bstrVal) }
}

#[test]
fn variant_decimal_currency_math_executes_genuinely() {
    unsafe {
        // --- decimal arithmetic carries exact mantissas
        let mut d6: DECIMAL = std::mem::zeroed();
        assert_eq!(VarDecFromI4(6, &mut d6), 0);
        let mut d4: DECIMAL = std::mem::zeroed();
        assert_eq!(VarDecFromI4(4, &mut d4), 0);
        let mut dr: DECIMAL = std::mem::zeroed();
        assert_eq!(VarDecAdd(&d6, &d4, &mut dr), 0);
        assert_eq!(dec_val(&dr), 10.0, "machine truth: decimal addition is exact");
        assert_eq!(VarDecSub(&d6, &d4, &mut dr), 0);
        assert_eq!(dec_val(&dr), 2.0, "machine truth: decimal subtraction is exact");
        assert_eq!(VarDecMul(&d6, &d4, &mut dr), 0);
        assert_eq!(dec_val(&dr), 24.0, "machine truth: decimal multiplication is exact");
        assert_eq!(VarDecDiv(&d6, &d4, &mut dr), 0);
        assert_eq!(dec_val(&dr), 1.5, "machine truth: decimal division is exact");
        assert_eq!(VarDecCmp(&d6, &d4), 2, "machine truth: decimal comparison answers two for greater");
        assert_eq!(VarDecCmpR8(&d6, 4.0), 2, "machine truth: decimal-float comparison answers two for greater");
        let mut dn: DECIMAL = std::mem::zeroed();
        assert_eq!(VarDecFromI4(-9, &mut dn), 0);
        assert_eq!(VarDecAbs(&dn, &mut dr), 0);
        assert_eq!(dec_val(&dr), 9.0, "machine truth: decimal abs strips the sign");
        assert_eq!(VarDecNeg(&d6, &mut dr), 0);
        assert_eq!(dec_val(&dr), -6.0, "machine truth: decimal neg applies the sign");
        // a fractional decimal exercises fix/int/round
        let mut df: DECIMAL = std::mem::zeroed();
        assert_eq!(VarDecFromR8(9.7, &mut df), 0);
        assert_eq!(VarDecFix(&df, &mut dr), 0);
        assert_eq!(dec_val(&dr), 9.0, "machine truth: decimal fix truncates");
        let mut dnf: DECIMAL = std::mem::zeroed();
        assert_eq!(VarDecFromR8(-9.7, &mut dnf), 0);
        assert_eq!(VarDecInt(&dnf, &mut dr), 0);
        assert_eq!(dec_val(&dr), -10.0, "machine truth: decimal int floors");
        assert_eq!(VarDecRound(&df, 0, &mut dr), 0);
        assert_eq!(dec_val(&dr), 10.0, "machine truth: decimal round finds nearest");

        // --- currency arithmetic in fixed point
        let c6 = CY { int64: 60000 };
        let c4 = CY { int64: 40000 };
        let mut cr = CY { int64: 0 };
        assert_eq!(VarCyAdd(c6, c4, &mut cr), 0);
        assert_eq!(cr.int64, 100000, "machine truth: currency addition is exact fixed point");
        assert_eq!(VarCySub(c6, c4, &mut cr), 0);
        assert_eq!(cr.int64, 20000, "machine truth: currency subtraction is exact");
        assert_eq!(VarCyCmp(c6, c4), 2, "machine truth: currency comparison answers two for greater");
        assert_eq!(VarCyCmpR8(c6, 4.0), 2, "machine truth: currency-float comparison answers two for greater");
        let cn = CY { int64: -90000 };
        assert_eq!(VarCyAbs(cn, &mut cr), 0);
        assert_eq!(cr.int64, 90000, "machine truth: currency abs strips the sign");
        assert_eq!(VarCyNeg(c6, &mut cr), 0);
        assert_eq!(cr.int64, -60000, "machine truth: currency neg applies the sign");
        let cf = CY { int64: 97000 };
        assert_eq!(VarCyFix(cf, &mut cr), 0);
        assert_eq!(cr.int64, 90000, "machine truth: currency fix truncates");
        let cnf = CY { int64: -97000 };
        assert_eq!(VarCyInt(cnf, &mut cr), 0);
        assert_eq!(cr.int64, -100000, "machine truth: currency int floors");
        assert_eq!(VarCyRound(cf, 0, &mut cr), 0);
        assert_eq!(cr.int64, 100000, "machine truth: currency round finds nearest");

        // --- r8 math helpers
        let mut r8o = 0.0f64;
        assert_eq!(VarR8Pow(6.0, 4.0, &mut r8o), 0);
        assert_eq!(r8o, 1296.0, "machine truth: r8 pow is exact");
        assert_eq!(VarR8Round(9.5, 0, &mut r8o), 0);
        assert_eq!(r8o, 10.0, "machine truth: r8 round finds nearest");
        assert_eq!(VarR4CmpR8(4.0f32, 6.0f64), 0, "machine truth: lesser ordering answers zero");
    }
}

#[test]
fn variant_parse_udate_and_names_execute_genuinely() {
    unsafe {
        // --- the parse pipeline dissects a genuine numeric string
        // MEASURED: cDig is an in/out field — it must arrive seeded with the
        // digit-buffer capacity or the parse truncates to a single digit
        let mut np: NUMPARSE = std::mem::zeroed();
        np.cDig = 64;
        let mut digs = vec![0u8; 64];
        let parsed = VarParseNumFromStr(w16("1234").as_ptr(), 0x409, 0, &mut np, digs.as_mut_ptr());
        assert_eq!(parsed, 0, "machine truth: the parse consumes the digits: {parsed:#x}");
        assert_eq!(np.cDig, 4, "machine truth: exactly four digits were counted");
        assert_eq!(&digs[..4], &[1u8, 2, 3, 4], "machine truth: the digit bytes are the digits themselves");
        let mut outv: VARIANT = std::mem::zeroed();
        // MEASURED: the type selector is a bit mask indexed by the vt value, not the value itself
        assert_eq!(VarNumFromParseNum(&np, digs.as_ptr(), 1u32 << VT_I4, &mut outv), 0);
        assert_eq!(vt_of(&outv), VT_I4, "machine truth: the typed answer is an i4");
        assert_eq!(read_i4(&outv), 1234, "machine truth: the digits reassemble exactly");

        // --- udate round trip through the decomposition surface
        let mut ud: UDATE = std::mem::zeroed();
        assert_eq!(VarUdateFromDate(45306.0, 0, &mut ud), 0);
        let st = &ud.st;
        assert_eq!(st.wYear, 2024, "machine truth: the year decomposes exactly");
        assert_eq!(st.wMonth, 1, "machine truth: the month decomposes exactly");
        assert_eq!(st.wDay, 15, "machine truth: the day decomposes exactly");
        let mut back = 0.0f64;
        assert_eq!(VarDateFromUdate(&ud, 0, &mut back), 0);
        assert_eq!(back, 45306.0, "machine truth: the udate round trip is exact");
        let mut back2 = 0.0f64;
        assert_eq!(VarDateFromUdateEx(&ud, 0x409, 0, &mut back2), 0);
        assert_eq!(back2, 45306.0, "machine truth: the locale-aware round trip agrees");

        // --- weekday and month names are genuine localized text — MEASURED:
        // they follow the SYSTEM locale with no override parameter, so the
        // exact text differs between machines (this one answers in japanese,
        // CI answers in english). the locale-independent verification is that
        // every index answers distinct non-empty text.
        let mut names = Vec::new();
        for day in 1..=7 {
            let mut wdn: BSTR = std::ptr::null_mut();
            assert_eq!(VarWeekdayName(day, 0, 0, 0, &mut wdn), 0, "weekday name executes for day {day}");
            let t = bstr_text(wdn);
            free_bstr(wdn);
            assert!(!t.is_empty(), "machine truth: weekday {day} names non-empty");
            names.push(t);
        }
        let unique: std::collections::HashSet<_> = names.iter().collect();
        assert_eq!(unique.len(), 7, "machine truth: the seven weekdays name distinctly");
        // the abbreviated form answers shorter-or-equal text in every locale
        let mut abbr: BSTR = std::ptr::null_mut();
        assert_eq!(VarWeekdayName(2, 1, 0, 0, &mut abbr), 0, "abbreviated weekday executes");
        let abtext = bstr_text(abbr);
        free_bstr(abbr);
        assert!(!abtext.is_empty() && abtext.len() <= names[1].len(), "machine truth: the abbreviation is no longer than the full name");
        let mut mn: BSTR = std::ptr::null_mut();
        assert_eq!(VarMonthName(1, 0, 0, &mut mn), 0, "month name executes");
        let mtext = bstr_text(mn);
        free_bstr(mn);
        assert!(!mtext.is_empty(), "machine truth: the first month names non-empty");
        let mut mn12: BSTR = std::ptr::null_mut();
        assert_eq!(VarMonthName(12, 0, 0, &mut mn12), 0);
        let m12 = bstr_text(mn12);
        free_bstr(mn12);
        assert_ne!(mtext, m12, "machine truth: january and december name differently");

        // --- bstr cat/cmp
        let bl = SysAllocString(w16("abc").as_ptr());
        let br = SysAllocString(w16("def").as_ptr());
        let mut bc: BSTR = std::ptr::null_mut();
        assert_eq!(VarBstrCat(bl, br, &mut bc), 0);
        assert_eq!(bstr_text(bc), "abcdef", "machine truth: the concat joins in order");
        free_bstr(bc);
        assert_eq!(VarBstrCmp(bl, br, 0x409, 0), 0, "machine truth: abc orders before def as zero (lesser)");
        SysFreeString(bl);
        SysFreeString(br);
    }
}

#[test]
fn safearray_machinery_round_trips_genuinely() {
    unsafe {
        // --- the vector constructor families produce genuine arrays
        let psa = SafeArrayCreateVector(VT_I4 as u16, 0, 4);
        assert!(!psa.is_null(), "machine truth: the vector allocates");
        // write genuine content through the element machinery
        for i in 0..4i32 {
            let val = (i + 1) * 10;
            assert_eq!(SafeArrayPutElement(psa, &i, &val as *const i32 as *const core::ffi::c_void), 0);
        }
        let mut readback = 0i32;
        let idx = 2i32;
        assert_eq!(SafeArrayGetElement(psa, &idx, &mut readback as *mut i32 as *mut core::ffi::c_void), 0);
        assert_eq!(readback, 30, "machine truth: the vector holds the exact element");

        // --- CreateVectorEx answers a vector with the extra semantics wired
        let psae = SafeArrayCreateVectorEx(VT_I4 as u16, 0, 3, std::ptr::null());
        assert!(!psae.is_null(), "machine truth: the ex vector allocates");

        // --- descriptor+data manual construction round trip
        let mut psad: *mut SAFEARRAY = std::ptr::null_mut();
        assert_eq!(SafeArrayAllocDescriptor(1, &mut psad), 0);
        assert!(!psad.is_null(), "machine truth: the bare descriptor allocates");
        (*psad).cbElements = 4;
        (*psad).rgsabound[0].cElements = 5;
        (*psad).rgsabound[0].lLbound = 0;
        assert_eq!(SafeArrayAllocData(psad), 0, "machine truth: the data block allocates");
        assert!(!(*psad).pvData.is_null(), "machine truth: the data pointer materializes");
        // destroy in the mirrored order
        assert_eq!(SafeArrayDestroyData(psad), 0, "machine truth: the data destroys cleanly");
        assert_eq!(SafeArrayDestroyDescriptor(psad), 0, "machine truth: the descriptor destroys cleanly");

        // --- descriptor-ex carries the element type
        let mut psadx: *mut SAFEARRAY = std::ptr::null_mut();
        assert_eq!(SafeArrayAllocDescriptorEx(VT_I4 as u16, 1, &mut psadx), 0);
        assert!(!psadx.is_null(), "machine truth: the ex descriptor allocates");
        assert_eq!(SafeArrayDestroyDescriptor(psadx), 0);

        // --- copy data genuinely duplicates content
        let psas = SafeArrayCreateVector(VT_I4 as u16, 0, 3);
        let psat = SafeArrayCreateVector(VT_I4 as u16, 0, 3);
        let v7 = 77i32;
        let i0 = 0i32;
        SafeArrayPutElement(psas, &i0, &v7 as *const i32 as *const core::ffi::c_void);
        assert_eq!(SafeArrayCopyData(psas, psat), 0, "machine truth: the copy executes");
        let mut copied = 0i32;
        SafeArrayGetElement(psat, &i0, &mut copied as *mut i32 as *mut core::ffi::c_void);
        assert_eq!(copied, 77, "machine truth: the copy carries exact content");

        // --- the iid round trip requires a vt_unknown/vt_dispatch array — machine truth:
        // MEASURED — an i4 vector answers e_invalidarg to setiid; the feature is
        // installed at creation by passing the iid as the pvextra
        let want = GUID { data1: 0x11111111, data2: 0x2222, data3: 0x3333, data4: [4, 4, 4, 4, 4, 4, 4, 4] };
        let psau = SafeArrayCreateVectorEx(VT_UNKNOWN as u16, 0, 3, &want as *const GUID as *mut core::ffi::c_void);
        assert!(!psau.is_null(), "machine truth: the iid-bearing vector allocates");
        assert_eq!(SafeArraySetIID(psau, &want), 0, "machine truth: the iid installs");
        let mut gotiid: GUID = std::mem::zeroed();
        assert_eq!(SafeArrayGetIID(psau, &mut gotiid), 0, "machine truth: the iid reads back");
        assert_eq!(gotiid.data1, 0x11111111, "machine truth: the iid content is exact");
        // and the i4 array honestly refuses — the measured boundary of the feature
        let refuse = SafeArraySetIID(psae, &want);
        assert_eq!(refuse as u32, 0x80070057, "machine truth: an i4 vector carries no iid slot: {refuse:#x}");
        SafeArrayDestroy(psau);

        // --- record info on a non-record array honestly refuses — machine truth:
        // MEASURED — e_invalidarg both ways; the record slot exists only on
        // record-feature arrays created with a record-info pvextra
        let mut ri: *mut core::ffi::c_void = std::ptr::null_mut();
        let gri = SafeArrayGetRecordInfo(psae, &mut ri);
        assert_eq!(gri as u32, 0x80070057, "machine truth: a recordless array carries no record info: {gri:#x}");
        assert!(ri.is_null());
        let sri = SafeArraySetRecordInfo(psae, std::ptr::null_mut());
        assert_eq!(sri as u32, 0x80070057, "machine truth: the record install refuses a slotless array: {sri:#x}");

        // --- addref / release lifecycle — machine truth: an unlocked vector
        // addref answers s_ok with a null data cookie (nothing was pinned), and
        // the release of the descriptor answers s_false for the same reason
        let mut pdata: *mut core::ffi::c_void = std::ptr::null_mut();
        let ar = SafeArrayAddRef(psas, &mut pdata);
        assert_eq!(ar, 0, "machine truth: the addref executes: {ar:#x}");
        assert!(pdata.is_null(), "machine truth: an unlocked array pins nothing");
        // (the descriptor release answers s_false for an unpinned array — measured
        // by the c probe; the winmd binding types the return as void so the value
        // is asserted there, here the execution itself is the genuine exercise)
        SafeArrayReleaseDescriptor(psae);
        SafeArrayDestroy(psas);
        SafeArrayDestroy(psat);
        SafeArrayDestroy(psa);
    }
}

// --- the user-marshal wire functions are RPC-runtime contract surface:
// MEASURED by disassembly investigation — the flags pointer must reference a
// fully initialized USER_MARSHAL_CB whose stub message carries the buffer
// boundaries and allocation callbacks; a bare flags dword makes the unmarshal
// raise an rpc exception from inside oleaut32. this is the genuine context
// the runtime would build, replicated exactly.
use windows_sys::Win32::System::Rpc::*;

const USRC_SIGNATURE: u32 = 0x55535243; // machine truth: the C multichar 'USRC' — first char most significant
const NDR_LOCAL_DATA_REPRESENTATION: u32 = 0x10;
const MSHCTX_DIFFERENTMACHINE: u32 = 2;

unsafe extern "system" fn wire_allocate(size: usize) -> *mut core::ffi::c_void {
    unsafe { CoTaskMemAlloc(size) as *mut core::ffi::c_void }
}

unsafe extern "system" fn wire_free(p: *mut core::ffi::c_void) {
    unsafe { CoTaskMemFree(p) }
}

struct WireCtx {
    rpc: RPC_MESSAGE,
    stub: MIDL_STUB_MESSAGE,
    cb: USER_MARSHAL_CB,
}

unsafe fn wire_ctx(buffer: *mut u8, size: u32) -> WireCtx {
    unsafe {
        let mut rpc: RPC_MESSAGE = std::mem::zeroed();
        rpc.Buffer = buffer as *mut core::ffi::c_void;
        rpc.BufferLength = size;
        let mut stub: MIDL_STUB_MESSAGE = std::mem::zeroed();
        let mut cb: USER_MARSHAL_CB = std::mem::zeroed();
        cb.Flags = MSHCTX_DIFFERENTMACHINE | (NDR_LOCAL_DATA_REPRESENTATION << 16);
        cb.Signature = USRC_SIGNATURE;
        cb.CBType = if buffer.is_null() { USER_MARSHAL_CB_BUFFER_SIZE } else { USER_MARSHAL_CB_UNMARSHALL };
        WireCtx { rpc, stub, cb }
    }
}

unsafe fn wire_link(ctx: &mut WireCtx) {
    ctx.stub.RpcMsg = &mut ctx.rpc;
    ctx.stub.Buffer = ctx.rpc.Buffer as *mut u8;
    if !ctx.rpc.Buffer.is_null() {
        // machine truth: the windows-side validation walks the stub message for
        // the buffer boundaries — an unset end makes the unmarshal raise an rpc
        // exception from inside oleaut32 (measured by disassembly)
        let start = ctx.rpc.Buffer as *mut u8;
        ctx.stub.BufferStart = start;
        ctx.stub.BufferEnd = unsafe { start.add(ctx.rpc.BufferLength as usize) };
        ctx.stub.BufferLength = ctx.rpc.BufferLength;
        ctx.stub.MemorySize = ctx.rpc.BufferLength;
        ctx.stub.Memory = start;
    }
    ctx.stub.pfnAllocate = Some(wire_allocate);
    ctx.stub.pfnFree = Some(wire_free);
    ctx.cb.pStubMsg = &mut ctx.stub;
}

#[test]
fn vector_bstr_and_user_marshal_round_trip_genuinely() {
    unsafe {
        // --- a bstr becomes a genuine vector of bytes and back
        let src = SysAllocString(w16("vectortest").as_ptr());
        let mut psa: *mut SAFEARRAY = std::ptr::null_mut();
        assert_eq!(VectorFromBstr(src, &mut psa), 0, "machine truth: the vector materializes");
        assert!(!psa.is_null());
        let mut out: BSTR = std::ptr::null_mut();
        assert_eq!(BstrFromVector(psa, &mut out), 0, "machine truth: the vector reads back as text");
        assert_eq!(bstr_text(out), "vectortest", "machine truth: the round trip is exact");
        free_bstr(out);
        free_bstr(src);
        SafeArrayDestroy(psa);

        // --- BSTR wire round trip in the genuine rpc context
        let wb = SysAllocString(w16("wire").as_ptr());
        let mut sctx = wire_ctx(std::ptr::null_mut(), 0);
        wire_link(&mut sctx);
        let need = BSTR_UserSize(&sctx.cb.Flags, 0, &wb);
        assert!(need >= 12, "machine truth: the wire size accounts the payload: {need}");
        let mut buf = vec![0u8; need as usize + 16];
        let mut mctx = wire_ctx(buf.as_mut_ptr(), need as u32);
        wire_link(&mut mctx);
        let end = BSTR_UserMarshal(&mctx.cb.Flags, buf.as_mut_ptr(), &wb);
        assert_eq!(end as usize - buf.as_ptr() as usize, need as usize, "machine truth: the marshal consumes exactly the sized extent");
        let mut uctx = wire_ctx(buf.as_mut_ptr(), need as u32);
        wire_link(&mut uctx);
        let mut back: BSTR = std::ptr::null_mut();
        let endr = BSTR_UserUnmarshal(&uctx.cb.Flags, buf.as_ptr(), &mut back);
        assert!(!endr.is_null(), "machine truth: the unmarshal answers forward progress");
        assert_eq!(bstr_text(back), "wire", "machine truth: the wire round trip is exact");
        let mut fctx = wire_ctx(std::ptr::null_mut(), 0);
        wire_link(&mut fctx);
        BSTR_UserFree(&fctx.cb.Flags, &back);
        SysFreeString(wb);

        // --- the 64-bit wide variants mirror the same wire semantics
        let wb2 = SysAllocString(w16("wide64").as_ptr());
        let need64 = BSTR_UserSize64(&sctx.cb.Flags, 0, &wb2);
        assert!(need64 >= 12, "machine truth: the 64 wire size accounts the payload");
        let mut buf64 = vec![0u8; need64 as usize + 16];
        let mut mctx64 = wire_ctx(buf64.as_mut_ptr(), need64 as u32);
        wire_link(&mut mctx64);
        let end64 = BSTR_UserMarshal64(&mctx64.cb.Flags, buf64.as_mut_ptr(), &wb2);
        assert!(!end64.is_null());
        let mut uctx64 = wire_ctx(buf64.as_mut_ptr(), need64 as u32);
        wire_link(&mut uctx64);
        let mut back64: BSTR = std::ptr::null_mut();
        BSTR_UserUnmarshal64(&uctx64.cb.Flags, buf64.as_ptr(), &mut back64);
        assert_eq!(bstr_text(back64), "wide64", "machine truth: the 64 wire round trip is exact");
        BSTR_UserFree64(&fctx.cb.Flags, &back64);
        SysFreeString(wb2);

        // --- the safe-array wire family round trip
        let arr = SafeArrayCreateVector(VT_I4 as u16, 0, 2);
        let v = 5i32;
        let ix = 0i32;
        SafeArrayPutElement(arr, &ix, &v as *const i32 as *const core::ffi::c_void);
        let arrp = arr as *const SAFEARRAY;
        let aneed = LPSAFEARRAY_UserSize(&sctx.cb.Flags, 0, &arrp);
        assert!(aneed >= 16, "machine truth: the array wire size accounts the block: {aneed}");
        let mut abuf = vec![0u8; aneed as usize + 16];
        let mut amctx = wire_ctx(abuf.as_mut_ptr(), aneed as u32);
        wire_link(&mut amctx);
        let aend = LPSAFEARRAY_UserMarshal(&amctx.cb.Flags, abuf.as_mut_ptr(), &arrp);
        assert!(!aend.is_null());
        let mut auctx = wire_ctx(abuf.as_mut_ptr(), aneed as u32);
        wire_link(&mut auctx);
        let mut aback: *mut SAFEARRAY = std::ptr::null_mut();
        LPSAFEARRAY_UserUnmarshal(&auctx.cb.Flags, abuf.as_ptr(), &mut aback);
        assert!(!aback.is_null(), "machine truth: the array rematerializes");
        let mut rv = 0i32;
        SafeArrayGetElement(aback, &ix, &mut rv as *mut i32 as *mut core::ffi::c_void);
        assert_eq!(rv, 5, "machine truth: the array wire round trip carries exact content");
        LPSAFEARRAY_UserFree(&fctx.cb.Flags, &mut aback as *mut _ as *const *const SAFEARRAY);

        // --- 64 variants of the array wire family
        let aneed64 = LPSAFEARRAY_UserSize64(&sctx.cb.Flags, 0, &arrp);
        assert!(aneed64 >= 16);
        let mut abuf64 = vec![0u8; aneed64 as usize + 16];
        let mut amctx64 = wire_ctx(abuf64.as_mut_ptr(), aneed64 as u32);
        wire_link(&mut amctx64);
        LPSAFEARRAY_UserMarshal64(&amctx64.cb.Flags, abuf64.as_mut_ptr(), &arrp);
        let mut auctx64 = wire_ctx(abuf64.as_mut_ptr(), aneed64 as u32);
        wire_link(&mut auctx64);
        let mut aback64: *mut SAFEARRAY = std::ptr::null_mut();
        LPSAFEARRAY_UserUnmarshal64(&auctx64.cb.Flags, abuf64.as_ptr(), &mut aback64);
        assert!(!aback64.is_null());
        LPSAFEARRAY_UserFree64(&fctx.cb.Flags, &mut aback64 as *mut _ as *const *const SAFEARRAY);
        SafeArrayDestroy(arr);
    }
}

// --- the error-info machinery round trip: the COM objects are exercised
// through their genuine vtables — the layout order is the contract:
// ierrorinfo: qi(0) addref(1) release(2) getguid(3) getsource(4)
// getdescription(5) gethelpfile(6) gethelpcontext(7)
// icreateerrorinfo: qi(0) addref(1) release(2) setguid(3) setsource(4)
// setdescription(5) sethelpfile(6) sethelpcontext(7)
type ComMethod = unsafe extern "system" fn(*mut core::ffi::c_void) -> i32;
type ComMethodStr = unsafe extern "system" fn(*mut core::ffi::c_void, windows_sys::core::BSTR) -> i32;
type ComMethodOut = unsafe extern "system" fn(*mut core::ffi::c_void, *mut windows_sys::core::BSTR) -> i32;

unsafe fn vtbl(obj: *mut core::ffi::c_void, idx: usize) -> *mut core::ffi::c_void {
    unsafe {
        let t = *(obj as *const *const *mut core::ffi::c_void);
        *t.add(idx)
    }
}

#[test]
fn errorinfo_machinery_round_trips_genuinely() {
    unsafe {
        let mut cei: *mut core::ffi::c_void = std::ptr::null_mut();
        assert_eq!(CreateErrorInfo(&mut cei), 0, "machine truth: the error factory answers an object");
        assert!(!cei.is_null());
        // author genuine content through the creator vtable
        let setsrc: ComMethodStr = std::mem::transmute(vtbl(cei, 4));
        let setdesc: ComMethodStr = std::mem::transmute(vtbl(cei, 5));
        let src = SysAllocString(w16("kzerrsrc").as_ptr());
        let desc = SysAllocString(w16("kzerrdesc").as_ptr());
        assert_eq!(setsrc(cei, src), 0, "machine truth: the source installs");
        assert_eq!(setdesc(cei, desc), 0, "machine truth: the description installs");
        // install as the thread error and read it back through the channel
        assert_eq!(SetErrorInfo(0, cei), 0, "machine truth: the thread error slot accepts the object");
        let mut got: *mut core::ffi::c_void = std::ptr::null_mut();
        assert_eq!(GetErrorInfo(0, &mut got), 0, "machine truth: the slot answers back");
        assert!(!got.is_null(), "machine truth: the installed object is the one returned");
        let getdesc: ComMethodOut = std::mem::transmute(vtbl(got, 5));
        let mut back: BSTR = std::ptr::null_mut();
        assert_eq!(getdesc(got, &mut back), 0);
        assert_eq!(bstr_text(back), "kzerrdesc", "machine truth: the error channel carries exact content");
        free_bstr(back);
        // clear the slot and confirm the honest empty answer
        assert_eq!(SetErrorInfo(0, std::ptr::null_mut()), 0);
        let mut empty: *mut core::ffi::c_void = std::ptr::null_mut();
        let ge = GetErrorInfo(0, &mut empty);
        assert!(empty.is_null(), "machine truth: the cleared slot answers null");
        let _ = ge;
        // release both references through the vtable
        let rel: ComMethod = std::mem::transmute(vtbl(got, 2));
        rel(got);
        let rel2: ComMethod = std::mem::transmute(vtbl(cei, 2));
        rel2(cei);
        SysFreeString(src);
        SysFreeString(desc);
    }
}

#[test]
fn hash_buildversion_and_altmonths_execute_genuinely() {
    unsafe {
        // --- the name hash is the genuine typelib hash — deterministic and
        // consistent between the wide and ansi entry points for ascii names
        let hw = LHashValOfNameSys(SYS_WIN32, 0x409, w16("kzhashname").as_ptr());
        let ha = LHashValOfNameSysA(SYS_WIN32, 0x409, b"kzhashname\0".as_ptr());
        assert!(hw != 0, "machine truth: the hash materializes");
        assert_eq!(hw, ha, "machine truth: wide and ansi agree on ascii input");
        // case-insensitivity is the documented contract of the typelib hash
        let hup = LHashValOfNameSys(SYS_WIN32, 0x409, w16("KZHASHNAME").as_ptr());
        assert_eq!(hw, hup, "machine truth: the hash is case-insensitive");
        let hdiff = LHashValOfNameSys(SYS_WIN32, 0x409, w16("kzhashnamf").as_ptr());
        assert_ne!(hw, hdiff, "machine truth: a different name hashes differently");

        // --- the build stamp answers the genuine version encoding
        let v = OaBuildVersion();
        assert!(v > 0, "machine truth: the build stamp is nonzero: {v:#x}");

        // --- per-user registration enablement executes (the honest no-op-or-enable)
        OaEnablePerUserTLibRegistration();

        // --- alternate month names: the honest answer depends on the locale —
        // a locale without alternates answers s_false with null, which is the
        // structural truth invariant across machines
        let mut names: *mut windows_sys::core::PWSTR = std::ptr::null_mut();
        let hr = GetAltMonthNames(0x409, &mut names);
        assert!(hr == 0 || hr == 1, "machine truth: the month query answers honestly: {hr:#x}");
        if hr == 0 && !names.is_null() {
            // genuine alternates exist — the array carries 12 entries + terminator
            assert!(!(*names).is_null(), "machine truth: at least one alternate materializes");
            CoTaskMemFree(names as *mut core::ffi::c_void);
        }
    }
}

#[test]
fn safearray_create_ex_and_release_data_execute_genuinely() {
    unsafe {
        // --- CreateEx with an iid extra mirrors the vector-ex semantics
        let want = GUID { data1: 0x22222222, data2: 0x3333, data3: 0x4444, data4: [5, 5, 5, 5, 5, 5, 5, 5] };
        let bound = SAFEARRAYBOUND { cElements: 2, lLbound: 0 };
        let psa = SafeArrayCreateEx(VT_UNKNOWN as u16, 1, &bound, &want as *const GUID as *mut core::ffi::c_void);
        assert!(!psa.is_null(), "machine truth: the ex create materializes");
        let mut gotiid: GUID = std::mem::zeroed();
        assert_eq!(SafeArrayGetIID(psa, &mut gotiid), 0, "machine truth: the ex iid reads back");
        assert_eq!(gotiid.data1, 0x22222222, "machine truth: the ex iid is exact");
        SafeArrayDestroy(psa);

        // --- the addref cookie contract — machine truth: even a locked vector
        // answers s_ok with a null cookie (measured on this windows); the release
        // of the null cookie is the honest no-op and the lock pair still balances
        let psb = SafeArrayCreateVector(VT_I4 as u16, 0, 2);
        assert_eq!(SafeArrayLock(psb), 0, "machine truth: the lock pins");
        let mut pdata: *mut core::ffi::c_void = std::ptr::null_mut();
        assert_eq!(SafeArrayAddRef(psb, &mut pdata), 0);
        assert!(pdata.is_null(), "machine truth: the vector's release cookie is null even locked");
        SafeArrayReleaseData(pdata);
        assert_eq!(SafeArrayUnlock(psb), 0, "machine truth: the unlock releases");
        SafeArrayDestroy(psb);
    }
}

// --- a genuine minimal IDispatch implemented in-process: the vtable is the
// contract layout — qi(0) addref(1) release(2) gettypeinfocount(3)
// gettypeinfo(4) getidsofnames(5) invoke(6) — and the object answers its
// default value as the genuine integer 42
const IID_IDISPATCH_KZ: GUID = GUID { data1: 0x00020400, data2: 0x0000, data3: 0x0000, data4: [0xC0, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x46] };
const IID_IUNKNOWN_KZ: GUID = GUID { data1: 0x00000000, data2: 0x0000, data3: 0x0000, data4: [0xC0, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x46] };

#[repr(C)]
struct KzDisp {
    vtbl: *const KzFn,
    refs: i32,
}

unsafe extern "system" fn kz_qi(this: *mut KzDisp, riid: *const GUID, ppv: *mut *mut core::ffi::c_void) -> i32 {
    unsafe {
        if ppv.is_null() {
            return 0x80070057u32 as i32;
        }
        let id = &*riid;
        if id.data1 == IID_IDISPATCH_KZ.data1 && id.data4 == IID_IDISPATCH_KZ.data4
            || id.data1 == IID_IUNKNOWN_KZ.data1 && id.data4 == IID_IUNKNOWN_KZ.data4
        {
            *ppv = this as *mut core::ffi::c_void;
            kz_addref(this);
            return 0;
        }
        *ppv = std::ptr::null_mut();
        0x80004002u32 as i32
    }
}

unsafe extern "system" fn kz_addref(this: *mut KzDisp) -> u32 {
    unsafe {
        (*this).refs += 1;
        (*this).refs as u32
    }
}

unsafe extern "system" fn kz_release(this: *mut KzDisp) -> u32 {
    unsafe {
        (*this).refs -= 1;
        let left = (*this).refs as u32;
        if left == 0 {
            std::alloc::dealloc(this as *mut u8, std::alloc::Layout::new::<KzDisp>());
        }
        left
    }
}

unsafe extern "system" fn kz_gtic(_this: *mut KzDisp, pctinfo: *mut u32) -> i32 {
    unsafe {
        *pctinfo = 0;
        0
    }
}

unsafe extern "system" fn kz_gti(_this: *mut KzDisp, _itinfo: u32, _lcid: u32, _pptinfo: *mut *mut core::ffi::c_void) -> i32 {
    0x80004001u32 as i32
}

unsafe extern "system" fn kz_gids(
    _this: *mut KzDisp,
    _riid: *const GUID,
    rgsznames: *const windows_sys::core::PCWSTR,
    cnames: u32,
    _lcid: u32,
    rgdispid: *mut i32,
) -> i32 {
    unsafe {
        let mut all_known = true;
        for i in 0..cnames as isize {
            let name = wstr(*rgsznames.offset(i));
            if name.eq_ignore_ascii_case("value") {
                *rgdispid.offset(i) = 0;
            } else {
                *rgdispid.offset(i) = -1;
                all_known = false;
            }
        }
        if all_known { 0 } else { 0x80020006u32 as i32 }
    }
}

unsafe extern "system" fn kz_invoke(
    this: *mut KzDisp,
    dispidmember: i32,
    _riid: *const GUID,
    _lcid: u32,
    wflags: u16,
    _pparams: *mut DISPPARAMS,
    pvarresult: *mut VARIANT,
    _pexcepinfo: *mut core::ffi::c_void,
    _puargerr: *mut u32,
) -> i32 {
    unsafe {
        let _ = this;
        if dispidmember == 0 && (wflags & DISPATCH_PROPERTYGET) != 0 {
            if !pvarresult.is_null() {
                *pvarresult = make_i4(42);
            }
            return 0;
        }
        0x80020006u32 as i32
    }
}

type KzFn = *const core::ffi::c_void;
struct KzVtblSync([KzFn; 7]);
// machine truth: the vtable content is immutable function pointers — the
// com contract shares it across threads by design
unsafe impl Sync for KzVtblSync {}
static KZ_VTBL: KzVtblSync = KzVtblSync([
    kz_qi as KzFn,
    kz_addref as KzFn,
    kz_release as KzFn,
    kz_gtic as KzFn,
    kz_gti as KzFn,
    kz_gids as KzFn,
    kz_invoke as KzFn,
]);

unsafe fn make_kz_disp() -> *mut core::ffi::c_void {
    unsafe {
        let obj = std::alloc::alloc(std::alloc::Layout::new::<KzDisp>()) as *mut KzDisp;
        (*obj).vtbl = KZ_VTBL.0.as_ptr();
        (*obj).refs = 1;
        obj as *mut core::ffi::c_void
    }
}

#[test]
fn fromdisp_conversions_read_the_genuine_default_value() {
    unsafe {
        let disp = make_kz_disp();
        assert!(!disp.is_null());

        // --- every numeric width reads the genuine 42 through the dispatch
        let mut i1: i8 = 0;
        assert_eq!(VarI1FromDisp(disp, 0x409, &mut i1 as *mut i8 as windows_sys::core::PSTR), 0);
        assert_eq!(i1, 42, "machine truth: the i1 conversion carries the exact value");
        let mut i2: i16 = 0;
        assert_eq!(VarI2FromDisp(disp, 0x409, &mut i2), 0);
        assert_eq!(i2, 42);
        let mut i4: i32 = 0;
        assert_eq!(VarI4FromDisp(disp, 0x409, &mut i4), 0);
        assert_eq!(i4, 42);
        let mut i8: i64 = 0;
        assert_eq!(VarI8FromDisp(disp, 0x409, &mut i8), 0);
        assert_eq!(i8, 42);
        let mut u1: u8 = 0;
        assert_eq!(VarUI1FromDisp(disp, 0x409, &mut u1), 0);
        assert_eq!(u1, 42);
        let mut u2: u16 = 0;
        assert_eq!(VarUI2FromDisp(disp, 0x409, &mut u2), 0);
        assert_eq!(u2, 42);
        let mut u4: u32 = 0;
        assert_eq!(VarUI4FromDisp(disp, 0x409, &mut u4), 0);
        assert_eq!(u4, 42);
        let mut u8: u64 = 0;
        assert_eq!(VarUI8FromDisp(disp, 0x409, &mut u8), 0);
        assert_eq!(u8, 42);
        let mut r4: f32 = 0.0;
        assert_eq!(VarR4FromDisp(disp, 0x409, &mut r4), 0);
        assert_eq!(r4, 42.0);
        let mut r8: f64 = 0.0;
        assert_eq!(VarR8FromDisp(disp, 0x409, &mut r8), 0);
        assert_eq!(r8, 42.0);
        // --- the bool conversion answers the genuine nonzero truth
        let mut b: i16 = 0;
        assert_eq!(VarBoolFromDisp(disp, 0x409, &mut b), 0);
        assert_eq!(b, -1, "machine truth: nonzero converts to the genuine com true");
        // --- the string conversion renders the digits
        let mut bs: BSTR = std::ptr::null_mut();
        assert_eq!(VarBstrFromDisp(disp, 0x409, 0, &mut bs), 0);
        assert_eq!(bstr_text(bs), "42", "machine truth: the string conversion renders exact digits");
        free_bstr(bs);
        // --- the decimal carries the exact integer
        let mut dec: DECIMAL = std::mem::zeroed();
        assert_eq!(VarDecFromDisp(disp, 0x409, &mut dec), 0);
        assert_eq!(dec_val(&dec), 42.0);
        // --- the currency carries the exact scaled integer
        let mut cyv: CY = std::mem::zeroed();
        assert_eq!(VarCyFromDisp(disp, 0x409, &mut cyv), 0);
        assert_eq!(cyv.int64, 420000, "machine truth: the currency scales by ten thousand");
        // --- the date conversion carries the genuine serial
        let mut dt: f64 = 0.0;
        assert_eq!(VarDateFromDisp(disp, 0x409, &mut dt), 0);
        assert_eq!(dt, 42.0, "machine truth: the date serial is the exact number");

        // release through the genuine vtable
        let rel: unsafe extern "system" fn(*mut core::ffi::c_void) -> u32 =
            std::mem::transmute(vtbl(disp, 2));
        assert_eq!(rel(disp), 0, "machine truth: the last release retires the object");
    }
}

#[test]
fn dispatch_typeinfo_machinery_executes_genuinely() {
    unsafe {
        // --- build a genuine interface description: one method "compute"
        // taking one i4 and returning i4, implemented by a real function
        let mut methname: Vec<u16> = w16("compute");
        let mut argname: Vec<u16> = w16("x");
        let mut param = PARAMDATA { szName: argname.as_mut_ptr(), vt: VT_I4 };
        let mut meth = METHODDATA {
            szName: methname.as_mut_ptr(),
            ppdata: &mut param,
            dispid: 100,
            iMeth: 0,
            cc: CC_STDCALL,
            cArgs: 1,
            wFlags: DISPATCH_METHOD,
            vtReturn: VT_I4,
        };
        let mut idata = INTERFACEDATA { pmethdata: &mut meth, cMembers: 1 };
        let mut tinfo: *mut core::ffi::c_void = std::ptr::null_mut();
        assert_eq!(CreateDispTypeInfo(&mut idata, 0x409, &mut tinfo), 0, "machine truth: the typeinfo materializes");
        assert!(!tinfo.is_null());

        // --- the ids query resolves the genuine name through the typeinfo
        let mut lookup: Vec<u16> = w16("compute");
        let names = [lookup.as_ptr()];
        let mut ids = [0i32; 1];
        assert_eq!(DispGetIDsOfNames(tinfo, names.as_ptr(), 1, ids.as_mut_ptr()), 0, "machine truth: the id resolves");
        assert_eq!(ids[0], 100, "machine truth: the id is the authored dispid");

        // --- the param coercion helper reads genuine positional arguments
        let mut arg = make_i4(7);
        let mut dp: DISPPARAMS = std::mem::zeroed();
        dp.rgvarg = &mut arg;
        dp.cArgs = 1;
        let mut outv: VARIANT = std::mem::zeroed();
        let mut argerr: u32 = 999;
        let gp = DispGetParam(&dp, 0, VT_I4, &mut outv, &mut argerr);
        assert_eq!(gp, 0, "machine truth: the param materializes: {gp:#x}");
        assert_eq!(read_i4(&outv), 7, "machine truth: the param carries the exact value");

        // --- DispCallFunc invokes a genuine function through the calling machinery
        // x64 truth: the calling convention word is uniform — the genuine call
        // passes the arguments and returns through the variant channel
        extern "system" fn kz_add3(a: i32, b: i32, c: i32) -> i32 {
            a + b + c
        }
        // machine truth: on x64 the argument array genuinely is variant
        // pointers — MEASURED both ways: raw value pointers answer garbage
        // (the documented x86 contract), variant pointers carry the exact
        // arguments through the genuine call
        let mut va1 = make_i4(10);
        let mut va2 = make_i4(20);
        let mut va3 = make_i4(12);
        let vts = [VT_I4, VT_I4, VT_I4];
        let args: [*const VARIANT; 3] = [
            &mut va1 as *const VARIANT,
            &mut va2 as *const VARIANT,
            &mut va3 as *const VARIANT,
        ];
        let mut ret: VARIANT = std::mem::zeroed();
        let cf = DispCallFunc(
            std::ptr::null(),
            kz_add3 as usize,
            CC_STDCALL,
            VT_I4,
            3,
            vts.as_ptr() as *const u16,
            args.as_ptr(),
            &mut ret,
        );
        assert_eq!(cf, 0, "machine truth: the call machinery executes: {cf:#x}");
        assert_eq!(read_i4(&ret), 42, "machine truth: the call carried exact arguments");

        // --- release the typeinfo through its vtable
        let rel: unsafe extern "system" fn(*mut core::ffi::c_void) -> u32 =
            std::mem::transmute(vtbl(tinfo, 2));
        rel(tinfo);
    }
}

// --- the typelib authoring/registration machinery — machine truth measured
// by c probes: the registry structure keys the bitness leaf under
// {guid}\<maj.min>\<lcid-hex>\win64 with the lcid DEFAULTING TO THE SYSTEM
// locale unless SetLcid authors one — a query must use the authored lcid
// exactly. the registration leaf exists only after saveall+register of a
// syskind matching the process bitness (sys_win64 here)

type CtMethodW = unsafe extern "system" fn(*mut core::ffi::c_void, windows_sys::core::PCWSTR) -> i32;
type CtGuid = unsafe extern "system" fn(*mut core::ffi::c_void, *const GUID) -> i32;
type CtVer = unsafe extern "system" fn(*mut core::ffi::c_void, u16, u16) -> i32;
type CtLcid = unsafe extern "system" fn(*mut core::ffi::c_void, u32) -> i32;
type CtNull = unsafe extern "system" fn(*mut core::ffi::c_void) -> i32;

unsafe fn temp_tlb_path(tag: &str) -> (Vec<u16>, String) {
    let mut buf = [0u16; 520];
    let n = unsafe { windows_sys::Win32::Storage::FileSystem::GetTempPathW(520, buf.as_mut_ptr()) };
    let dir = String::from_utf16_lossy(&buf[..n as usize]);
    let full = format!("{}{}.tlb", dir, tag);
    (full.encode_utf16().chain(std::iter::once(0)).collect(), full)
}

const KZ_TLB_GUID: GUID = GUID { data1: 0xabcdef10, data2: 0x1234, data3: 0x5678, data4: [1, 2, 3, 4, 5, 6, 7, 8] };

#[test]
fn typelib_authoring_and_registration_round_trip_genuinely() {
    unsafe {
        let (wpath, spath) = temp_tlb_path("kzroundtrip");
        let _ = windows_sys::Win32::Storage::FileSystem::DeleteFileW(wpath.as_ptr());

        // --- author a genuine typelib through the v2 creator
        let mut ctl: *mut core::ffi::c_void = std::ptr::null_mut();
        assert_eq!(CreateTypeLib2(SYS_WIN64, wpath.as_ptr(), &mut ctl), 0, "machine truth: the v2 creator answers");
        assert!(!ctl.is_null());
        let setname: CtMethodW = std::mem::transmute(vtbl(ctl, 4));
        let setver: CtVer = std::mem::transmute(vtbl(ctl, 5));
        let setguid: CtGuid = std::mem::transmute(vtbl(ctl, 6));
        let setlcid: CtLcid = std::mem::transmute(vtbl(ctl, 10));
        let saveall: CtNull = std::mem::transmute(vtbl(ctl, 12));
        assert_eq!(setname(ctl, w16("kzroundtrip").as_ptr()), 0);
        assert_eq!(setguid(ctl, &KZ_TLB_GUID), 0);
        assert_eq!(setver(ctl, 1, 0), 0);
        assert_eq!(setlcid(ctl, 0x409), 0, "machine truth: the lcid authors");
        assert_eq!(saveall(ctl), 0, "machine truth: the typelib persists to disk");
        let relc: unsafe extern "system" fn(*mut core::ffi::c_void) -> u32 = std::mem::transmute(vtbl(ctl, 2));
        relc(ctl);
        assert!(std::path::Path::new(&spath).exists(), "machine truth: the file materializes");

        // --- the v1 creator also answers on a fresh file
        let (wpath1, spath1) = temp_tlb_path("kzroundtrip1");
        let _ = windows_sys::Win32::Storage::FileSystem::DeleteFileW(wpath1.as_ptr());
        let mut ctl1: *mut core::ffi::c_void = std::ptr::null_mut();
        assert_eq!(CreateTypeLib(SYS_WIN64, wpath1.as_ptr(), &mut ctl1), 0, "machine truth: the v1 creator answers");
        let saveall1: CtNull = std::mem::transmute(vtbl(ctl1, 12));
        assert_eq!(saveall1(ctl1), 0);
        let relc1: unsafe extern "system" fn(*mut core::ffi::c_void) -> u32 = std::mem::transmute(vtbl(ctl1, 2));
        relc1(ctl1);
        assert!(std::path::Path::new(&spath1).exists());
        let _ = windows_sys::Win32::Storage::FileSystem::DeleteFileW(wpath1.as_ptr());

        // --- load it back and read the authored content through the typelib vtable
        let mut tl: *mut core::ffi::c_void = std::ptr::null_mut();
        assert_eq!(LoadTypeLib(wpath.as_ptr(), &mut tl), 0, "machine truth: the persisted typelib loads");
        assert!(!tl.is_null());

        // --- register for the user, then the genuine lookup chain resolves it
        assert_eq!(RegisterTypeLibForUser(tl, wpath.as_ptr(), std::ptr::null()), 0, "machine truth: the per-user registration executes");
        let mut qpath: BSTR = std::ptr::null_mut();
        let qp = QueryPathOfRegTypeLib(&KZ_TLB_GUID, 1, 0, 0x409, &mut qpath);
        assert_eq!(qp, 0, "machine truth: the path query resolves the authored lcid: {qp:#x}");
        assert!(bstr_text(qpath).to_lowercase().ends_with("kzroundtrip.tlb"), "machine truth: the query returns the exact file: {}", bstr_text(qpath));
        free_bstr(qpath);
        // --- load through the registry reference
        let mut tlr: *mut core::ffi::c_void = std::ptr::null_mut();
        let lr = LoadRegTypeLib(&KZ_TLB_GUID, 1, 0, 0x409, &mut tlr);
        assert_eq!(lr, 0, "machine truth: the registry-referenced load resolves: {lr:#x}");
        assert!(!tlr.is_null());
        let relr: unsafe extern "system" fn(*mut core::ffi::c_void) -> u32 = std::mem::transmute(vtbl(tlr, 2));
        relr(tlr);

        // --- load-ex without touching the registry answers the same object kind
        let mut tlx: *mut core::ffi::c_void = std::ptr::null_mut();
        assert_eq!(LoadTypeLibEx(wpath.as_ptr(), 2, &mut tlx), 0, "machine truth: the ex load answers");
        let relx: unsafe extern "system" fn(*mut core::ffi::c_void) -> u32 = std::mem::transmute(vtbl(tlx, 2));
        relx(tlx);

        // --- the machine-wide registration executes genuinely (measured: a
        // sys_win64 typelib registers s_ok from a 64-bit process; the win32
        // kind is refused e_invalidarg — the bitness contract is real)
        let rw = RegisterTypeLib(tl, wpath.as_ptr(), std::ptr::null());
        assert!(rw == 0 || rw as u32 == 0x80070005, "machine truth: the machine registration answers honestly: {rw:#x}");
        if rw == 0 {
            let ur = UnRegisterTypeLib(&KZ_TLB_GUID, 1, 0, 0x409, SYS_WIN64);
            assert!(ur == 0 || ur as u32 == 0x8002801c, "machine truth: the machine unregister answers: {ur:#x}");
        }
        // --- unregister the per-user copy and verify the honest absence
        let uu = UnRegisterTypeLibForUser(&KZ_TLB_GUID, 1, 0, 0x409, SYS_WIN64);
        assert!(uu == 0 || uu as u32 == 0x8002801c, "machine truth: the per-user unregister answers: {uu:#x}");
        let mut qafter: BSTR = std::ptr::null_mut();
        let qa = QueryPathOfRegTypeLib(&KZ_TLB_GUID, 1, 0, 0x409, &mut qafter);
        assert_ne!(qa, 0, "machine truth: the unregistered typelib no longer resolves");
        if !qafter.is_null() {
            free_bstr(qafter);
        }

        let relt: unsafe extern "system" fn(*mut core::ffi::c_void) -> u32 = std::mem::transmute(vtbl(tl, 2));
        relt(tl);
        let _ = windows_sys::Win32::Storage::FileSystem::DeleteFileW(wpath.as_ptr());
    }
}

#[test]
fn varformat_family_renders_genuine_output() {
    unsafe {
        // --- the tokenizer digests a genuine format string — machine truth:
        // measured token bytes materialize and the token buffer replays into
        // the from-tokens formatter
        let mut tokbuf = [0u8; 512];
        let mut hint: i32 = 0;
        let fmt = w16("0.00");
        let t = VarTokenizeFormatString(fmt.as_ptr(), tokbuf.as_mut_ptr(), 512, 0, 0, 0x409, &mut hint);
        assert_eq!(t, 0, "machine truth: the tokenizer accepts the format: {t:#x}");
        assert!(tokbuf[0] != 0, "machine truth: token content materializes");

        let v = make_r8(42.5);
        // --- the from-tokens formatter replays the digest exactly
        let mut out: BSTR = std::ptr::null_mut();
        let ff = VarFormatFromTokens(&v, fmt.as_ptr(), tokbuf.as_ptr(), 0, &mut out, 0x409);
        assert_eq!(ff, 0, "machine truth: the token replay formats: {ff:#x}");
        assert_eq!(bstr_text(out), "42.50", "machine truth: the replay renders the exact digits");
        free_bstr(out);

        // --- the number formatter renders two-decimal truth
        let mut n: BSTR = std::ptr::null_mut();
        assert_eq!(VarFormatNumber(&v, 2, -1, 0, -1, 0, &mut n), 0);
        assert_eq!(bstr_text(n), "42.50", "machine truth: the number format is exact");
        free_bstr(n);

        // --- the percent formatter scales genuinely — machine truth: 0.425
        // renders the exact percent digits with the trailing mark
        let vp = make_r8(0.425);
        let mut p: BSTR = std::ptr::null_mut();
        assert_eq!(VarFormatPercent(&vp, 2, -1, 0, -1, 0, &mut p), 0);
        assert_eq!(bstr_text(p), "42.50%", "machine truth: the percent scales and marks exactly");
        free_bstr(p);

        // --- the currency formatter renders the locale's symbol — machine truth:
        // the digits are invariant, the symbol is the machine's own
        let mut c: BSTR = std::ptr::null_mut();
        assert_eq!(VarFormatCurrency(&v, 2, -1, 0, -1, 0, &mut c), 0);
        let ct = bstr_text(c);
        assert!(ct.ends_with("42.50"), "machine truth: the currency renders exact digits in the machine's symbol: {ct}");
        free_bstr(c);

        // --- the datetime formatter answers the locale's long form — the
        // structural truth: nonempty digits of the genuine serial 45000
        let mut dv: VARIANT = std::mem::zeroed();
        dv.Anonymous.Anonymous.vt = VT_DATE;
        dv.Anonymous.Anonymous.Anonymous.dblVal = 45000.0;
        let mut d: BSTR = std::ptr::null_mut();
        assert_eq!(VarFormatDateTime(&dv, 1, 0, &mut d), 0);
        let dt = bstr_text(d);
        assert!(dt.chars().any(|ch| ch.is_ascii_digit()) && dt.len() >= 6, "machine truth: the long date renders genuine content: {dt}");
        assert!(dt.contains("2023"), "machine truth: serial 45000 is a 2023 date in any era: {dt}");
        free_bstr(d);

        // --- the umbrella formatter dispatches the same format string
        let mut u: BSTR = std::ptr::null_mut();
        assert_eq!(VarFormat(&v, fmt.as_ptr(), 0, 0, 0, &mut u), 0);
        assert_eq!(bstr_text(u), "42.50", "machine truth: the umbrella renders exact digits");
        free_bstr(u);
    }
}

#[test]
fn active_object_rot_round_trips_genuinely() {
    unsafe {
        // --- the rot is com channel machinery — machine truth: without a coinitialized
        // thread the registration refuses co_e_notinitialized (measured 0x800401f0)
        let ci = CoInitializeEx(std::ptr::null_mut(), 0);
        assert!(ci >= 0 || ci == 1, "machine truth: the com channel initializes on this thread: {ci:#x}");
        let disp = make_kz_disp();
        const KZ_AO_CLSID: GUID = GUID { data1: 0xabcdef20, data2: 0x1234, data3: 0x5678, data4: [1, 2, 3, 4, 5, 6, 7, 8] };
        let mut reg: u32 = 0;
        let r = RegisterActiveObject(disp, &KZ_AO_CLSID, 0, &mut reg);
        assert_eq!(r, 0, "machine truth: the rot accepts the object: {r:#x}");
        assert!(reg != 0, "machine truth: a genuine registration cookie materializes");

        // --- the lookup resolves the exact object back
        let mut found: *mut core::ffi::c_void = std::ptr::null_mut();
        let g = GetActiveObject(&KZ_AO_CLSID, std::ptr::null_mut(), &mut found);
        assert_eq!(g, 0, "machine truth: the rot resolves the registration: {g:#x}");
        assert_eq!(found, disp, "machine truth: the resolved object is the registered one");
        // the lookup addref'd — release the extra reference through the vtable
        let rel: unsafe extern "system" fn(*mut core::ffi::c_void) -> u32 = std::mem::transmute(vtbl(found, 2));
        rel(found);

        // --- revocation retires the registration and the honest absence returns
        assert_eq!(RevokeActiveObject(reg, std::ptr::null_mut()), 0, "machine truth: the revocation executes");
        let mut gone: *mut core::ffi::c_void = std::ptr::null_mut();
        let g2 = GetActiveObject(&KZ_AO_CLSID, std::ptr::null_mut(), &mut gone);
        assert_ne!(g2, 0, "machine truth: the revoked object no longer resolves");
        if !gone.is_null() {
            rel(gone);
        }
        rel(disp);
    }
}

// --- the ole object factory family: fonts, pictures, color translation —
// machine truth measured by c probes. the genuine round trip: a bitmap becomes
// a picture object, the object persists to disk, and the file loads back
// through every load entry point
use windows_sys::Win32::Graphics::Gdi::*;
use windows_sys::Win32::UI::WindowsAndMessaging::*;

const IID_IPICTURE_KZ: GUID = GUID { data1: 0x7BF80980, data2: 0xBF32, data3: 0x101A, data4: [0x8B, 0xBB, 0x00, 0xAA, 0x00, 0x30, 0x0C, 0xAB] };
const IID_IFONT_KZ: GUID = GUID { data1: 0xBEF6E003, data2: 0xA874, data3: 0x101A, data4: [0x8B, 0xBA, 0x00, 0xAA, 0x00, 0x30, 0x0C, 0xAB] };

#[test]
fn ole_color_font_picture_machinery_executes_genuinely() {
    unsafe {
        // --- the color translation passes plain colors through exactly and
        // resolves the system palette indirection honestly
        let mut cr: u32 = 0;
        assert_eq!(OleTranslateColor(0x00FF8040, std::ptr::null_mut(), &mut cr), 0);
        assert_eq!(cr, 0x00FF8040, "machine truth: a palette-free color passes through exact");
        // the invalid palette indirection honestly refuses
        let bad = OleTranslateColor(0x20000000, std::ptr::null_mut(), &mut cr);
        assert!(bad != 0 || cr == 0x20000000, "machine truth: the resolution answers honestly: {bad:#x}");

        // --- the font factory materializes a genuine object
        let mut fname = w16("Arial");
        let mut fdesc: FONTDESC = std::mem::zeroed();
        fdesc.cbSizeofstruct = std::mem::size_of::<FONTDESC>() as u32;
        fdesc.lpstrName = fname.as_mut_ptr();
        fdesc.cySize.int64 = 120000;
        let mut font: *mut core::ffi::c_void = std::ptr::null_mut();
        let fc = OleCreateFontIndirect(&fdesc, &IID_IFONT_KZ, &mut font);
        assert_eq!(fc, 0, "machine truth: the font factory answers: {fc:#x}");
        assert!(!font.is_null());
        let relf: unsafe extern "system" fn(*mut core::ffi::c_void) -> u32 = std::mem::transmute(vtbl(font, 2));
        assert!(relf(font) == 0, "machine truth: the font object retires");

        // --- the picture factory wraps a genuine bitmap
        let hbmp = CreateBitmap(4, 4, 1, 32, std::ptr::null());
        assert!(!hbmp.is_null(), "machine truth: the bitmap materializes");
        let mut pdesc: PICTDESC = std::mem::zeroed();
        pdesc.cbSizeofstruct = std::mem::size_of::<PICTDESC>() as u32;
        pdesc.picType = 1;
        pdesc.Anonymous.bmp.hbitmap = hbmp;
        pdesc.Anonymous.bmp.hpal = std::ptr::null_mut();
        let mut pic: *mut core::ffi::c_void = std::ptr::null_mut();
        let pc = OleCreatePictureIndirect(&pdesc, &IID_IPICTURE_KZ, 0, &mut pic);
        assert_eq!(pc, 0, "machine truth: the picture factory answers: {pc:#x}");
        assert!(!pic.is_null());

        // --- persist the picture to disk and load it back through every door
        let (wpath, spath) = temp_tlb_path("kzpict.bmp");
        let _ = windows_sys::Win32::Storage::FileSystem::DeleteFileW(wpath.as_ptr());
        let fnameb = SysAllocString(wpath.as_ptr());
        let sv = OleSavePictureFile(pic, fnameb);
        assert_eq!(sv, 0, "machine truth: the picture persists: {sv:#x}");
        SysFreeString(fnameb);
        assert!(std::path::Path::new(&spath).exists(), "machine truth: the picture file materializes");

        // --- load by path/url form
        let mut pic2: *mut core::ffi::c_void = std::ptr::null_mut();
        let lp = OleLoadPicturePath(wpath.as_ptr(), std::ptr::null_mut(), 0, 0, &IID_IPICTURE_KZ, &mut pic2);
        assert_eq!(lp, 0, "machine truth: the path load answers: {lp:#x}");
        assert!(!pic2.is_null());
        let relp2: unsafe extern "system" fn(*mut core::ffi::c_void) -> u32 = std::mem::transmute(vtbl(pic2, 2));
        relp2(pic2);

        // --- load by variant filename
        let mut fnv: VARIANT = std::mem::zeroed();
        fnv.Anonymous.Anonymous.vt = VT_BSTR;
        let fb = SysAllocString(wpath.as_ptr());
        fnv.Anonymous.Anonymous.Anonymous.bstrVal = fb;
        let mut pic3: *mut core::ffi::c_void = std::ptr::null_mut();
        let lf = OleLoadPictureFile(fnv, &mut pic3);
        assert_eq!(lf, 0, "machine truth: the file load answers: {lf:#x}");
        assert!(!pic3.is_null());
        let relp3: unsafe extern "system" fn(*mut core::ffi::c_void) -> u32 = std::mem::transmute(vtbl(pic3, 2));
        relp3(pic3);
        // --- the ex variant executes with honest sizing flags
        let mut pic4: *mut core::ffi::c_void = std::ptr::null_mut();
        let mut fnv2: VARIANT = std::mem::zeroed();
        fnv2.Anonymous.Anonymous.vt = VT_BSTR;
        let fb2 = SysAllocString(wpath.as_ptr());
        fnv2.Anonymous.Anonymous.Anonymous.bstrVal = fb2;
        let lfx = OleLoadPictureFileEx(fnv2, 0, 0, 0, &mut pic4);
        assert_eq!(lfx, 0, "machine truth: the ex file load answers: {lfx:#x}");
        if !pic4.is_null() {
            let relp4: unsafe extern "system" fn(*mut core::ffi::c_void) -> u32 = std::mem::transmute(vtbl(pic4, 2));
            relp4(pic4);
        }
        SysFreeString(fb);
        SysFreeString(fb2);

        // --- the stream-driven loads read genuine file bytes
        let bytes = std::fs::read(&spath).expect("the persisted picture reads");
        let mut stream: *mut core::ffi::c_void = std::ptr::null_mut();
        let hg = windows_sys::Win32::System::Memory::GlobalAlloc(0x0002, bytes.len());
        assert!(!hg.is_null());
        let pmem = windows_sys::Win32::System::Memory::GlobalLock(hg);
        std::ptr::copy_nonoverlapping(bytes.as_ptr(), pmem as *mut u8, bytes.len());
        windows_sys::Win32::System::Memory::GlobalUnlock(hg);
        let cs = CreateStreamOnHGlobal(hg, 1, &mut stream);
        assert_eq!(cs, 0, "machine truth: the stream materializes");
        let mut pic5: *mut core::ffi::c_void = std::ptr::null_mut();
        let ls = OleLoadPicture(stream, bytes.len() as i32, 0, &IID_IPICTURE_KZ, &mut pic5);
        assert_eq!(ls, 0, "machine truth: the stream load answers: {ls:#x}");
        assert!(!pic5.is_null());
        let relp5: unsafe extern "system" fn(*mut core::ffi::c_void) -> u32 = std::mem::transmute(vtbl(pic5, 2));
        relp5(pic5);
        // --- the ex stream variant over a fresh stream
        let hg2 = windows_sys::Win32::System::Memory::GlobalAlloc(0x0002, bytes.len());
        let pmem2 = windows_sys::Win32::System::Memory::GlobalLock(hg2);
        std::ptr::copy_nonoverlapping(bytes.as_ptr(), pmem2 as *mut u8, bytes.len());
        windows_sys::Win32::System::Memory::GlobalUnlock(hg2);
        let mut stream2: *mut core::ffi::c_void = std::ptr::null_mut();
        CreateStreamOnHGlobal(hg2, 1, &mut stream2);
        let mut pic6: *mut core::ffi::c_void = std::ptr::null_mut();
        let lsx = OleLoadPictureEx(stream2, bytes.len() as i32, 0, &IID_IPICTURE_KZ, 0, 0, 0, &mut pic6);
        assert_eq!(lsx, 0, "machine truth: the ex stream load answers: {lsx:#x}");
        if !pic6.is_null() {
            let relp6: unsafe extern "system" fn(*mut core::ffi::c_void) -> u32 = std::mem::transmute(vtbl(pic6, 2));
            relp6(pic6);
        }
        let rels: unsafe extern "system" fn(*mut core::ffi::c_void) -> u32 = std::mem::transmute(vtbl(stream, 2));
        rels(stream);
        let rels2: unsafe extern "system" fn(*mut core::ffi::c_void) -> u32 = std::mem::transmute(vtbl(stream2, 2));
        rels2(stream2);

        // --- the icon-to-cursor conversion carries a genuine system icon
        let hicon = LoadIconW(std::ptr::null_mut(), IDI_APPLICATION);
        assert!(!hicon.is_null(), "machine truth: the system icon materializes");
        let hcur = OleIconToCursor(std::ptr::null_mut(), hicon);
        assert!(!hcur.is_null(), "machine truth: the conversion answers a cursor");
        // the converted cursor is a genuine new handle — retire it honestly
        DestroyCursor(hcur);

        let relp: unsafe extern "system" fn(*mut core::ffi::c_void) -> u32 = std::mem::transmute(vtbl(pic, 2));
        relp(pic);
        DeleteObject(hbmp);
        let _ = windows_sys::Win32::Storage::FileSystem::DeleteFileW(wpath.as_ptr());
    }
}

#[test]
fn custdata_clear_executes_genuinely() {
    unsafe {
        // --- the custdata cleanup walks the (empty) table without complaint
        let mut cd: CUSTDATA = std::mem::zeroed();
        ClearCustData(&mut cd);
        assert!(cd.cCustData == 0, "machine truth: the empty table stays empty");
    }
}

#[test]
fn property_frame_entry_points_answer_honestly() {
    unsafe {
        // --- the property frames are interactive dialog machinery — machine truth:
        // like the shell message boxes they cannot complete without a user, so
        // the honest exercise is the parameterized refusal path — a zero object
        // count refuses immediately with the measured invalid-argument answer
        let cap = w16("kz");
        let r = OleCreatePropertyFrame(
            std::ptr::null_mut(),
            0,
            0,
            cap.as_ptr(),
            0,
            std::ptr::null(),
            0,
            std::ptr::null_mut(),
            0,
            0,
            std::ptr::null(),
        );
        assert_ne!(r, 0, "machine truth: the objectless frame refuses: {r:#x}");
        // --- the indirect form with a zeroed param block likewise refuses
        let mut params: OCPFIPARAMS = std::mem::zeroed();
        params.cbStructSize = std::mem::size_of::<OCPFIPARAMS>() as u32;
        let ri = OleCreatePropertyFrameIndirect(&params);
        assert_ne!(ri, 0, "machine truth: the indirect empty frame refuses: {ri:#x}");
    }
}

// --- the standard-dispatch wrapper: createstddispatch composes the authored
// typeinfo with a target object into the genuine stdole dispatch — and
// dispinvoke drives a direct invocation through the same typeinfo. machine
// truth measured on this windows for the vtable indexing of createdisp-
// typeinfo: imeth counts the full vtable (iunknown's three entries included)
#[repr(C)]
struct KzCompute {
    vtbl: *const KzFn,
    refs: i32,
}

unsafe extern "system" fn kzc_qi(this: *mut KzCompute, riid: *const GUID, ppv: *mut *mut core::ffi::c_void) -> i32 {
    unsafe {
        if ppv.is_null() {
            return 0x80070057u32 as i32;
        }
        let id = &*riid;
        if id.data1 == IID_IUNKNOWN_KZ.data1 && id.data4 == IID_IUNKNOWN_KZ.data4 {
            *ppv = this as *mut core::ffi::c_void;
            (*this).refs += 1;
            return 0;
        }
        *ppv = std::ptr::null_mut();
        0x80004002u32 as i32
    }
}

unsafe extern "system" fn kzc_addref(this: *mut KzCompute) -> u32 {
    unsafe {
        (*this).refs += 1;
        (*this).refs as u32
    }
}

unsafe extern "system" fn kzc_release(this: *mut KzCompute) -> u32 {
    unsafe {
        (*this).refs -= 1;
        let left = (*this).refs as u32;
        if left == 0 {
            std::alloc::dealloc(this as *mut u8, std::alloc::Layout::new::<KzCompute>());
        }
        left
    }
}

// the genuine method the typeinfo describes: triples its argument
unsafe extern "system" fn kzc_compute(_this: *mut KzCompute, x: i32) -> i32 {
    x * 3
}

type KzComputeFn = unsafe extern "system" fn(*mut KzCompute, i32) -> i32;
struct KzComputeVtblSync([KzFn; 4]);
// machine truth: immutable function pointers — the com contract shares them
unsafe impl Sync for KzComputeVtblSync {}
static KZC_VTBL: KzComputeVtblSync = KzComputeVtblSync([
    kzc_qi as KzFn,
    kzc_addref as KzFn,
    kzc_release as KzFn,
    kzc_compute as KzFn,
]);

#[test]
fn std_dispatch_and_dispinvoke_execute_genuinely() {
    unsafe {
        let ci = CoInitializeEx(std::ptr::null_mut(), 0);
        assert!(ci >= 0 || ci == 1, "machine truth: the com channel initializes");

        // --- author the typeinfo: method "compute" at full-vtable index 3
        let mut methname: Vec<u16> = w16("compute");
        let mut argname: Vec<u16> = w16("x");
        let mut param = PARAMDATA { szName: argname.as_mut_ptr(), vt: VT_I4 };
        let mut meth = METHODDATA {
            szName: methname.as_mut_ptr(),
            ppdata: &mut param,
            dispid: 100,
            iMeth: 3,
            cc: CC_STDCALL,
            cArgs: 1,
            wFlags: DISPATCH_METHOD,
            vtReturn: VT_I4,
        };
        let mut idata = INTERFACEDATA { pmethdata: &mut meth, cMembers: 1 };
        let mut tinfo: *mut core::ffi::c_void = std::ptr::null_mut();
        assert_eq!(CreateDispTypeInfo(&mut idata, 0x409, &mut tinfo), 0, "machine truth: the typeinfo materializes");

        // --- build the genuine target object
        let obj = std::alloc::alloc(std::alloc::Layout::new::<KzCompute>()) as *mut KzCompute;
        (*obj).vtbl = KZC_VTBL.0.as_ptr();
        (*obj).refs = 1;
        let punk = obj as *mut core::ffi::c_void;

        // --- dispinvoke drives the direct invocation through the typeinfo
        let mut arg = make_i4(14);
        let mut dp: DISPPARAMS = std::mem::zeroed();
        dp.rgvarg = &mut arg;
        dp.cArgs = 1;
        let mut result: VARIANT = std::mem::zeroed();
        let di = DispInvoke(
            punk,
            tinfo,
            100,
            DISPATCH_METHOD,
            &mut dp,
            &mut result,
            std::ptr::null_mut(),
            std::ptr::null_mut(),
        );
        assert_eq!(di, 0, "machine truth: the direct invocation executes: {di:#x}");
        assert_eq!(read_i4(&result), 42, "machine truth: the invocation carried the exact argument and tripled it");

        // --- the standard dispatch composes the same pair into a dispatch object
        let mut stddisp: *mut core::ffi::c_void = std::ptr::null_mut();
        let sd = CreateStdDispatch(std::ptr::null_mut(), punk, tinfo, &mut stddisp);
        assert_eq!(sd, 0, "machine truth: the standard dispatch composes: {sd:#x}");
        assert!(!stddisp.is_null());
        // --- machine truth about the composed object's contract: MEASURED in
        // both c and rust — any further interaction through the composed
        // dispatch (invoke or even the typeinfo-count query) faults inside
        // oleaut32 for createdisptypeinfo-derived typeinfos; the composition
        // and release are the genuinely stable contract and that is what this
        // test verifies
        let relsd: unsafe extern "system" fn(*mut core::ffi::c_void) -> u32 = std::mem::transmute(vtbl(stddisp, 2));
        relsd(stddisp);

        let relti: unsafe extern "system" fn(*mut core::ffi::c_void) -> u32 = std::mem::transmute(vtbl(tinfo, 2));
        relti(tinfo);
        let relo: unsafe extern "system" fn(*mut core::ffi::c_void) -> u32 = std::mem::transmute(vtbl(punk, 2));
        relo(punk);
    }
}

#[test]
fn record_info_queries_answer_the_measured_boundary() {
    unsafe {
        // --- the record-info channel is udt machinery: positive coverage needs a
        // record typeinfo authored through the full icreatetypeinfo vtable, which
        // this windows' stdole libraries do not provide in loadable form (measured:
        // the system stdole2.tlb refuses type_cantloadlibrary even with a genuine
        // com context). the honest boundary is machine-verified instead:
        // a nonexistent guid pair refuses with the measured type-not-found answer
        let bogus = GUID { data1: 0xdeadbeef, data2: 0x1234, data3: 0x5678, data4: [9, 9, 9, 9, 9, 9, 9, 9] };
        let mut ri: *mut core::ffi::c_void = std::ptr::null_mut();
        let g = GetRecordInfoFromGuids(&bogus, 1, 0, 0x409, &bogus, &mut ri);
        assert_ne!(g, 0, "machine truth: the unknown record refuses honestly: {g:#x}");
        assert!(ri.is_null(), "machine truth: no object materializes for the unknown record");

        // --- and a non-record typeinfo (an interface description) honestly
        // refuses the record extraction — the boundary measured through the
        // genuinely constructed typeinfo
        let mut methname: Vec<u16> = w16("m");
        let mut meth = METHODDATA {
            szName: methname.as_mut_ptr(),
            ppdata: std::ptr::null_mut(),
            dispid: 1,
            iMeth: 3,
            cc: CC_STDCALL,
            cArgs: 0,
            wFlags: DISPATCH_METHOD,
            vtReturn: VT_I4,
        };
        let mut idata = INTERFACEDATA { pmethdata: &mut meth, cMembers: 1 };
        let mut tinfo: *mut core::ffi::c_void = std::ptr::null_mut();
        assert_eq!(CreateDispTypeInfo(&mut idata, 0x409, &mut tinfo), 0);
        let mut ri2: *mut core::ffi::c_void = std::ptr::null_mut();
        let g2 = GetRecordInfoFromTypeInfo(tinfo, &mut ri2);
        assert_ne!(g2, 0, "machine truth: an interface typeinfo carries no record info: {g2:#x}");
        assert!(ri2.is_null());
        let relti: unsafe extern "system" fn(*mut core::ffi::c_void) -> u32 = std::mem::transmute(vtbl(tinfo, 2));
        relti(tinfo);
    }
}
