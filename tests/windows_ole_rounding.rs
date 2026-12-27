#![cfg(all(windows, target_arch = "x86"))]

// All inputs are finite. Check range after rounding, before narrowing the result.
const OVERFLOW: i32 = 0x8002_000a_u32.cast_signed();

macro_rules! convert {
    ($api:ident, $src:ty, $dst:ty, $x:expr, $max:expr) => {{
        #[link(name = "oleaut32")]
        unsafe extern "system" {
            fn $api(value: $src, result: *mut $dst) -> i32;
        }
        let x: $src = $x;
        let rounded = f64::from(x).round_ties_even();
        let high: f64 = $max;
        let low = if <$dst>::MIN == 0 { 0.0 } else { -high };
        let mut output = [<$dst>::from_ne_bytes([0x55; size_of::<$dst>()]); 3];
        let mut expected = output;
        let status = if (low..high).contains(&rounded) {
            expected[1] = rounded as $dst;
            0
        } else {
            OVERFLOW
        };
        // SAFETY: a naturally aligned output of the declared type lies between guards.
        let got = unsafe { $api(x, &raw mut output[1]) };
        assert_eq!((got, output), (status, expected), "{} {x:?}", stringify!($api));
    }};
}

// Windows x86 rejected +2^62 for I8 and accepted -2^62. UI8 used the full
// unsigned range. These limits were measured for both source precisions.
fn check_double(x: f64) {
    convert!(VarI1FromR8, f64, i8, x, 128.0);
    convert!(VarUI1FromR8, f64, u8, x, 256.0);
    convert!(VarI2FromR8, f64, i16, x, 32768.0);
    convert!(VarUI2FromR8, f64, u16, x, 65536.0);
    convert!(VarI4FromR8, f64, i32, x, 2147483648.0);
    convert!(VarUI4FromR8, f64, u32, x, 4294967296.0);
    convert!(VarI8FromR8, f64, i64, x, 2.0_f64.powi(62));
    convert!(VarUI8FromR8, f64, u64, x, 2.0_f64.powi(64));
}

fn check_single(x: f32) {
    convert!(VarI1FromR4, f32, i8, x, 128.0);
    convert!(VarUI1FromR4, f32, u8, x, 256.0);
    convert!(VarI2FromR4, f32, i16, x, 32768.0);
    convert!(VarUI2FromR4, f32, u16, x, 65536.0);
    convert!(VarI4FromR4, f32, i32, x, 2147483648.0);
    convert!(VarUI4FromR4, f32, u32, x, 4294967296.0);
    convert!(VarI8FromR4, f32, i64, x, 2.0_f64.powi(62));
    convert!(VarUI8FromR4, f32, u64, x, 2.0_f64.powi(64));
}

#[test]
fn integer_limits_and_nearest_even() {
    for p in [0, 1, 2, 7, 8, 15, 16, 23, 24, 31, 32, 52, 53, 61, 62, 63, 64] {
        for quarter in -8..=8 {
            let a = 2.0_f64.powi(p) + f64::from(quarter) / 4.0;
            let b = a as f32;
            for x in [a.next_down(), a, a.next_up()] {
                check_double(x);
                check_double(-x);
            }
            for x in [b.next_down(), b, b.next_up()] {
                check_single(x);
                check_single(-x);
            }
        }
    }
}

#[test]
fn signed_i8_binary_neighbors() {
    for sign in [-1.0, 1.0] {
        for offset in -1024..=1024 {
            let x = f64::from_bits(0x43d0_0000_0000_0000u64.wrapping_add_signed(offset));
            let y = f32::from_bits(0x5e80_0000u32.wrapping_add_signed(i32::try_from(offset).unwrap()));
            convert!(VarI8FromR8, f64, i64, sign * x, 2.0_f64.powi(62));
            convert!(VarI8FromR4, f32, i64, (sign as f32) * y, 2.0_f64.powi(62));
        }
    }
}

#[repr(C)]
struct Decimal {
    reserved: u16,
    scale: u8,
    sign: u8,
    high: u32,
    low: u64,
}

#[link(name = "oleaut32")]
unsafe extern "system" {
    fn VarI8FromUI8(value: u64, out: *mut i64) -> i32;
    fn VarI8FromDec(value: *const Decimal, out: *mut i64) -> i32;
}

#[test]
fn i8_limits_depend_on_source_type() {
    assert_eq!(size_of::<Decimal>(), 16);
    for power in [31, 32, 52, 53, 61, 62, 63] {
        for delta in -2050..=2050 {
            let n = (1u64 << power).wrapping_add_signed(delta);
            for fill in [0x5555_5555_5555_5555_i64, 0xaaaa_aaaa_aaaa_aaaa_u64.cast_signed()] {
                let mut out = fill;
                // SAFETY: out is aligned and writable.
                let result = unsafe { VarI8FromUI8(n, &raw mut out) };
                let expected = i64::try_from(n).map_or((OVERFLOW, fill), |i| (0, i));
                assert_eq!((result, out), expected, "UI8 {n}");
                for sign in [0, 0x80] {
                    let dec = Decimal { reserved: 0, scale: 0, sign, high: 0, low: n };
                    let value = if sign == 0 { i128::from(n) } else { -i128::from(n) };
                    let expected = i64::try_from(value).map_or((OVERFLOW, fill), |i| (0, i));
                    out = fill;
                    // SAFETY: the initialized DECIMAL and output are separate live objects.
                    let result = unsafe { VarI8FromDec(&raw const dec, &raw mut out) };
                    assert_eq!((result, out), expected, "DECIMAL {value}");
                }
            }
        }
    }
}
