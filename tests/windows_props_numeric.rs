#![cfg(all(windows, target_arch = "x86"))]

// Only scalar tags with an inline payload are used. Both x86 layouts place
// the 8-byte numeric union after the tag and three reserved words.
#[repr(u16)]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Tag {
    Empty = 0, Null = 1, I2 = 2, I4 = 3, R4 = 4, R8 = 5, Currency = 6,
    Boolean = 11, I1 = 16, Ui1 = 17, Ui2 = 18, Ui4 = 19, I8 = 20, Ui8 = 21,
    Int = 22, Uint = 23,
}

#[repr(C)]
struct Scalar {
    tag: Tag,
    reserved: [u16; 3],
    payload: u64,
}

fn expected(input: &Scalar, signed: bool, bits: u32) -> (u32, i128) {
    let x = input.payload;
    let value = match input.tag {
        Tag::Empty | Tag::Null => 0,
        Tag::Boolean => return (0, if x == 0 { 0 } else { -1 }),
        Tag::Currency => return (0x8002_8ca0, 0),
        Tag::I1 => i128::from(x as i8),
        Tag::Ui1 => i128::from(x as u8),
        Tag::I2 => i128::from(x as i16),
        Tag::Ui2 => i128::from(x as u16),
        Tag::I4 | Tag::Int => i128::from(x as i32),
        Tag::Ui4 | Tag::Uint => i128::from(x as u32),
        Tag::I8 => i128::from(x.cast_signed()),
        Tag::Ui8 => i128::from(x),
        Tag::R4 | Tag::R8 => {
            let f = if input.tag == Tag::R4 {
                f64::from(f32::from_bits(x as u32))
            } else {
                f64::from_bits(x)
            };
            let n = f.round_ties_even() as i128;
            let width = if bits == 64 && signed { 62 } else { bits - u32::from(signed) };
            let end = 1_i128 << width;
            return if ((if signed { -end } else { 0 })..end).contains(&n) {
                (0, n)
            } else {
                (0x8002_000a, 0)
            };
        }
    };
    let end = 1_i128 << (bits - u32::from(signed));
    if ((if signed { -end } else { 0 })..end).contains(&value) {
        (0, value)
    } else {
        (0x8007_0216, 0)
    }
}

macro_rules! pair {
    ($v:expr, $dst:ty, $plain:ident, $default:ident) => {{
        #[link(name = "propsys")]
        unsafe extern "system" {
            fn $plain(input: *const Scalar, out: *mut $dst) -> i32;
            fn $default(input: *const Scalar, fallback: $dst) -> $dst;
        }
        let (hr, value) = expected($v, <$dst>::MIN != 0, <$dst>::BITS);
        for fill in [0x55, 0xaa] {
            let seed = <$dst>::from_ne_bytes([fill; size_of::<$dst>()]);
            let mut out = [seed; 3];
            // SAFETY: the input has a scalar tag and a valid payload. The
            // writable middle element is aligned and guarded on both sides.
            let got = unsafe { $plain($v, &raw mut out[1]) };
            let fallback = unsafe { $default($v, seed) };
            let converted = value as $dst;
            assert_eq!(got.cast_unsigned(), hr, "{}", stringify!($plain));
            assert_eq!(out, [seed, converted, seed], "{}", stringify!($plain));
            let want = if hr == 0 && $v.tag != Tag::Empty { converted } else { seed };
            assert_eq!(fallback, want, "{}", stringify!($default));
        }
    }};
}

#[test]
fn scalar_ranges_and_defaults() {
    assert_eq!(size_of::<Scalar>(), 16);
    let check = |tag: Tag, payload: u64| {
        let input = Scalar { tag, reserved: [0; 3], payload };
        let v = &input;
        pair!(v, i16, VariantToInt16, VariantToInt16WithDefault);
        pair!(v, u16, VariantToUInt16, VariantToUInt16WithDefault);
        pair!(v, i32, VariantToInt32, VariantToInt32WithDefault);
        pair!(v, u32, VariantToUInt32, VariantToUInt32WithDefault);
        pair!(v, i64, VariantToInt64, VariantToInt64WithDefault);
        pair!(v, u64, VariantToUInt64, VariantToUInt64WithDefault);
        pair!(v, i16, PropVariantToInt16, PropVariantToInt16WithDefault);
        pair!(v, u16, PropVariantToUInt16, PropVariantToUInt16WithDefault);
        pair!(v, i32, PropVariantToInt32, PropVariantToInt32WithDefault);
        pair!(v, u32, PropVariantToUInt32, PropVariantToUInt32WithDefault);
        pair!(v, i64, PropVariantToInt64, PropVariantToInt64WithDefault);
        pair!(v, u64, PropVariantToUInt64, PropVariantToUInt64WithDefault);
    };
    for (tag, payload) in [
        (Tag::Empty, 0), (Tag::Null, 0), (Tag::Boolean, 0), (Tag::Boolean, 65535),
        (Tag::Currency, 15000), (Tag::Currency, (-25000_i64).cast_unsigned()),
        (Tag::Currency, 10000),
    ] {
        check(tag, payload);
    }
    // Vary inactive bytes independently from the destination and fallback.
    for (tag, bits) in [
        (Tag::I1, 8), (Tag::Ui1, 8), (Tag::I2, 16), (Tag::Ui2, 16),
        (Tag::I4, 32), (Tag::Ui4, 32), (Tag::Int, 32), (Tag::Uint, 32),
    ] {
        let mask = (1_u64 << bits) - 1;
        for low in [0, 1, 127, 128, 255, 32767, 32768, 65535, mask / 2, mask / 2 + 1, mask] {
            for fill in [0, 0x55, 0xaa] {
                check(tag, (low & mask) | (u64::from_ne_bytes([fill; 8]) & !mask));
            }
        }
    }
    for power in [0, 1, 15, 16, 31, 32, 52, 53, 62, 63, 64] {
        for offset in -8..=8 {
            for sign in [-1_i128, 1] {
                let n = sign * ((1_i128 << power) + i128::from(offset));
                if let Ok(x) = i64::try_from(n) {
                    check(Tag::I8, x.cast_unsigned());
                }
                if let Ok(x) = u64::try_from(n) {
                    check(Tag::Ui8, x);
                }
                let f = (sign as f64) * (2.0_f64.powi(power) + f64::from(offset) / 4.0);
                for high in [0, 0x5555_5555_u64, 0xaaaa_aaaa] {
                    check(Tag::R4, (high << 32) | u64::from((f as f32).to_bits()));
                }
                check(Tag::R8, f.to_bits());
            }
        }
    }
}
