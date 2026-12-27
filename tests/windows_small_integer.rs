#![cfg(all(windows, target_arch = "x86"))]

const OVERFLOW: i32 = 0x8002_000a_u32.cast_signed();

#[repr(C)]
#[derive(Debug, Copy, Clone, PartialEq, Eq)]
struct Decimal {
    reserved: u16,
    scale: u8,
    sign: u8,
    high: u32,
    low: u64,
}

// The output is the middle element. Check both guards and the complete output,
// including the original destination on DISP_E_OVERFLOW.
macro_rules! check {
    ($api:ident, $src:ty, $dst:ty, $x:expr, $initial:expr, $expected:expr) => {{
        #[link(name = "oleaut32")]
        unsafe extern "system" {
            fn $api(input: $src, output: *mut $dst) -> i32;
        }
        let init = $initial;
        let mut out = [init; 3];
        let (status, value) = $expected;
        // SAFETY: out[1] has the declared size and alignment and out remains live.
        let hr = unsafe { $api($x, &raw mut out[1]) };
        assert_eq!((hr, out), (status, [init, value, init]), "{} {}", stringify!($api), $x);
    }};
}

macro_rules! integer {
    ($api:ident, $src:ty, $dst:ty, $x:expr, $fill:expr) => {{
        let init = <$dst>::from_ne_bytes([$fill; size_of::<$dst>()]);
        let result = <$dst>::try_from($x).map_or((OVERFLOW, init), |value| (0, value));
        check!($api, $src, $dst, $x, init, result);
    }};
}

macro_rules! other {
    ($src:ty, $x:expr, $fill:expr, $boolean:ident, $single:ident, $double:ident, $cy:ident, $dec:ident) => {{
        let input = i64::from($x);
        let word = u16::from_ne_bytes([$fill; 2]);
        let long = u64::from_ne_bytes([$fill; 8]);
        check!($boolean, $src, i16, $x, word.cast_signed(), (0, if input == 0 { 0 } else { -1 }));
        check!($single, $src, f32, $x, f32::from_ne_bytes([$fill; 4]), (0, f32::from($x)));
        check!($double, $src, f64, $x, f64::from_ne_bytes([$fill; 8]), (0, f64::from($x)));
        check!($cy, $src, i64, $x, long.cast_signed(), (0, input * 10_000));
        let before = Decimal {
            reserved: word, scale: $fill, sign: $fill,
            high: u32::from_ne_bytes([$fill; 4]), low: long,
        };
        let expected = Decimal {
            reserved: word, scale: 0, sign: if input < 0 { 0x80 } else { 0 },
            high: 0, low: input.unsigned_abs(),
        };
        check!($dec, $src, Decimal, $x, before, (0, expected));
    }};
}

#[test]
fn convert_all_i8_inputs() {
    for x in i8::MIN..=i8::MAX {
        for fill in [0x55, 0xaa] {
            integer!(VarUI1FromI1, i8, u8, x, fill);
            integer!(VarI2FromI1, i8, i16, x, fill);
            integer!(VarUI2FromI1, i8, u16, x, fill);
            integer!(VarI4FromI1, i8, i32, x, fill);
            integer!(VarUI4FromI1, i8, u32, x, fill);
            integer!(VarI8FromI1, i8, i64, x, fill);
            integer!(VarUI8FromI1, i8, u64, x, fill);
            other!(i8, x, fill,
                VarBoolFromI1, VarR4FromI1, VarR8FromI1, VarCyFromI1, VarDecFromI1);
        }
    }
}

#[test]
fn convert_all_u8_inputs() {
    for x in u8::MIN..=u8::MAX {
        for fill in [0x55, 0xaa] {
            integer!(VarI1FromUI1, u8, i8, x, fill);
            integer!(VarI2FromUI1, u8, i16, x, fill);
            integer!(VarUI2FromUI1, u8, u16, x, fill);
            integer!(VarI4FromUI1, u8, i32, x, fill);
            integer!(VarUI4FromUI1, u8, u32, x, fill);
            integer!(VarI8FromUI1, u8, i64, x, fill);
            integer!(VarUI8FromUI1, u8, u64, x, fill);
            other!(u8, x, fill,
                VarBoolFromUI1, VarR4FromUI1, VarR8FromUI1, VarCyFromUI1, VarDecFromUI1);
        }
    }
}

#[test]
fn convert_all_i16_inputs() {
    for x in i16::MIN..=i16::MAX {
        for fill in [0x55, 0xaa] {
            integer!(VarI1FromI2, i16, i8, x, fill);
            integer!(VarUI1FromI2, i16, u8, x, fill);
            integer!(VarUI2FromI2, i16, u16, x, fill);
            integer!(VarI4FromI2, i16, i32, x, fill);
            integer!(VarUI4FromI2, i16, u32, x, fill);
            integer!(VarI8FromI2, i16, i64, x, fill);
            integer!(VarUI8FromI2, i16, u64, x, fill);
            other!(i16, x, fill,
                VarBoolFromI2, VarR4FromI2, VarR8FromI2, VarCyFromI2, VarDecFromI2);
        }
    }
}

#[test]
fn convert_all_u16_inputs() {
    for x in u16::MIN..=u16::MAX {
        for fill in [0x55, 0xaa] {
            integer!(VarI1FromUI2, u16, i8, x, fill);
            integer!(VarUI1FromUI2, u16, u8, x, fill);
            integer!(VarI2FromUI2, u16, i16, x, fill);
            integer!(VarI4FromUI2, u16, i32, x, fill);
            integer!(VarUI4FromUI2, u16, u32, x, fill);
            integer!(VarI8FromUI2, u16, i64, x, fill);
            integer!(VarUI8FromUI2, u16, u64, x, fill);
            other!(u16, x, fill,
                VarBoolFromUI2, VarR4FromUI2, VarR8FromUI2, VarCyFromUI2, VarDecFromUI2);
        }
    }
}
