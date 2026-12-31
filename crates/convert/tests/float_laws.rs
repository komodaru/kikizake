//! The clear conversions of Direct3D 12 (spec/d3d12.txt D3D12.CLEAR.*) for every 32-bit float: each
//! law runs over all 2^32 bit patterns, so it is a proof for the whole domain (kind exhaustive).
use kikizake_convert::{flush_denormal, r32_float_texel, to_int, to_small_float, to_snorm, to_srgb, to_unorm};

mod every;
use every::all_u32;

/// a small float's value (e exponent, m mantissa bits, the sign bit above them when signed)
fn small_value(h: u64, e: u32, m: u32, signed: bool) -> f64 {
    let (ex, man) = ((h >> m) & ((1 << e) - 1), h & ((1 << m) - 1));
    let bias = (1i32 << (e - 1)) - 1;
    let v = if ex == 0 { man as f64 * 2f64.powi(1 - bias - m as i32) } else { (1.0 + man as f64 / (1u64 << m) as f64) * 2f64.powi(ex as i32 - bias) };
    if signed && h >> (e + m) & 1 == 1 { -v } else { v }
}

/// D3D12.CLEAR.DENORM: a denormal input is 0 of its sign, every other input kept
#[test]
fn denormals_are_flushed_for_every_float() {
    assert_eq!(all_u32(|v| {
        let f = f32::from_bits(v);
        let r = flush_denormal(v);
        if f.is_subnormal() { r == v & 0x8000_0000 } else { r == v }
    }), None);
}

// Range-check the result before narrowing: the conversion to f64 is then
// exact, and out-of-range results still fail the same reference condition.
fn unorm_nearest_pair(v: u32) -> bool {
    let c = f32::from_bits(v);
    let a = std::hint::black_box(to_unorm(c, 8));
    let b = std::hint::black_box(to_unorm(c, 16));
    if c.is_nan() { return (a == 0) & (b == 0); }
    if c <= 0.0 { return (a == 0) & (b == 0); }
    if c >= 1.0 { return (a == 255) & (b == 65535); }
    let p = f64::from(c * 255.0);
    let q = f64::from(c * 65535.0);
    (a <= 255 && (f64::from(a as u32) - p).abs() <= 0.5)
    & (b <= 65535 && (f64::from(b as u32) - q).abs() <= 0.5)
}

/// D3D12.CLEAR.UNORM: for every float: NaN 0, at most 0 is 0, at least 1 is 2^n - 1, and in between
/// the nearest of the 2^n levels to c (2^n - 1), the product taken in f32 as the measurement says
#[test]
fn unorm_is_the_nearest_level_for_every_float() {
    // Both widths check every word. Keep each production result opaque to
    // the optimizer, even where the endpoint answer is a known constant.
    if let Some(v) = all_u32(unorm_nearest_pair) {
        let c = f32::from_bits(v);
        for n in [8u32, 16] {
            let m = ((1u64 << n) - 1) as f32;
            let r = to_unorm(c, n);
            let near = if c.is_nan() || c <= 0.0 {
                r == 0
            } else if c >= 1.0 {
                r == (1 << n) - 1
            } else {
                let p = f64::from(c * m);
                (r as f64 - p).abs() <= 0.5 && r <= (1 << n) - 1
            };
            assert!(near, "n {n} bits {v:08x}");
        }
        panic!("paired UNORM law predicate disagrees at {v:08x}");
    }
}

/// The tiny-input shortcut leaves the original f32 product and ties-even
/// rule unchanged, also for widths outside the usual channel formats.
#[test]
fn unorm_tiny_product_preserves_original_rounding() {
    let old = |c: f32, n: u32| {
        if c.is_nan() { return 0; }
        let m = ((1u64 << n) - 1) as f32;
        if c <= 0.0 { return 0; }
        let rounded = if c >= 1.0 { m } else { (c * m).round_ties_even() };
        rounded as u64
    };
    for n in 0..64u32 {
        let edge = f32::from_bits(126u32.saturating_sub(n) << 23);
        for c in [edge.next_down(), edge, edge.next_up(), 0.0, -0.0, f32::MIN_POSITIVE,
                  0.5, 1.0, f32::INFINITY, f32::NEG_INFINITY, f32::NAN, -f32::NAN] {
            assert_eq!(to_unorm(c, n), old(c, n), "width {n} bits {:08x}", c.to_bits());
        }
        // Cover every binary32 exponent and representative mantissas,
        // including both signs, subnormals and NaN payloads.
        for ex in 0..=255u32 {
            for man in [0, 1, 0x0f_ffff, 0x10_0000, 0x3f_ffff, 0x40_0000, 0x7f_fffe, 0x7f_ffff] {
                let bits = ex << 23 | man;
                for raw in [bits, bits | 0x8000_0000] {
                    let c = f32::from_bits(raw);
                    assert_eq!(to_unorm(c, n), old(c, n), "width {n} bits {raw:08x}");
                }
            }
        }
    }
    // The original scale expression is still reached (or skipped for NaN)
    // at unsupported widths. Compare both successful and panicking behavior,
    // without depending on the build's overflow-check setting.
    for n in [64u32, 65, 127, u32::MAX] {
        let n = std::hint::black_box(n);
        for c in [0.0, -0.0, f32::from_bits(1), 0.25, -0.25, 0.5, 1.0,
                  f32::INFINITY, f32::NEG_INFINITY, f32::NAN, -f32::NAN] {
            let expected = std::panic::catch_unwind(|| old(c, n));
            let actual = std::panic::catch_unwind(|| to_unorm(c, n));
            match (actual, expected) {
                (Ok(a), Ok(b)) => assert_eq!(a, b, "width {n} bits {:08x}", c.to_bits()),
                (Err(_), Err(_)) => {}
                _ => panic!("unsupported width behavior differs: {n}, {:08x}", c.to_bits()),
            }
        }
    }
}

/// Check every adjacent pair in order. Each lane starts with its predecessor,
/// so a decrease at a lane boundary is tested too, and the lowest failure wins.
fn first_decrease(last: u32, f: impl Fn(u32) -> u64 + Sync) -> Option<u32> {
    let n = u64::try_from(std::thread::available_parallelism().map_or(4, |n| n.get()).min(16)).unwrap();
    let count = u64::from(last);
    std::thread::scope(|s| {
        let hs: Vec<_> = (0..n).map(|k| {
            let f = &f;
            let lo = k.wrapping_mul(count).checked_div(n).unwrap();
            let hi = k.wrapping_add(1).wrapping_mul(count).checked_div(n).unwrap();
            s.spawn(move || {
                if lo == hi { return None; }
                let mut prev = f(u32::try_from(lo).unwrap());
                for v in lo.wrapping_add(1)..=hi {
                    let v = u32::try_from(v).unwrap();
                    let now = f(v);
                    if now < prev { return Some(v); }
                    prev = now;
                }
                None
            })
        }).collect();
        hs.into_iter().filter_map(|h| h.join().unwrap()).min()
    })
}

#[test]
fn monotonic_lanes_check_every_boundary_and_return_the_first_decrease() {
    assert_eq!(first_decrease(0, u64::from), None);
    assert_eq!(first_decrease(31, u64::from), None);
    for broken in 2..=31 {
        assert_eq!(first_decrease(31, |v| if v == broken { 0 } else { u64::from(v) }), Some(broken));
    }
}

/// D3D12.CLEAR.UNORM: the conversion never decreases: over the floats 0..1 in order (their bit
/// patterns are in order)
#[test]
fn unorm_never_decreases() {
    for n in [8u32, 16] {
        assert_eq!(to_unorm(0.0, n), 0);
        assert_eq!(first_decrease(1.0f32.to_bits(), |v| to_unorm(f32::from_bits(v), n)), None, "n {n}");
    }
}

// Every binary32 word has a unique (magnitude, sign) pair. Each worker
// visits a disjoint range of the 31-bit magnitudes; both raw signs are
// independently converted and checked for every magnitude.
fn all_sign_magnitudes(f: impl Fn(u32) -> bool + Sync) -> Option<u32> {
    let lanes = std::thread::available_parallelism().map_or(4, |n| n.get()).min(16);
    let count = 1u64 << 31;
    let chunk = count / lanes as u64;
    std::thread::scope(|s| {
        let hs: Vec<_> = (0..lanes as u64).map(|k| {
            let f = &f;
            s.spawn(move || {
                let lo = k * chunk;
                let hi = if k + 1 == lanes as u64 { count } else { lo + chunk };
                (lo..hi).map(|v| v as u32).find(|&v| !f(v))
            })
        }).collect();
        hs.into_iter().filter_map(|h| h.join().unwrap()).min()
    })
}

fn snorm_sign_pair(magnitude: u32) -> bool {
    let c = f32::from_bits(magnitude);
    let d = f32::from_bits(magnitude | 0x8000_0000);
    let a = std::hint::black_box(to_snorm(c, 8));
    let an = std::hint::black_box(to_snorm(d, 8));
    let b = std::hint::black_box(to_snorm(c, 16));
    let bn = std::hint::black_box(to_snorm(d, 16));
    if c.is_nan() { return (a == 0) & (an == 0) & (b == 0) & (bn == 0); }
    let oa = (an == a.wrapping_neg() & 255) & (a == an.wrapping_neg() & 255);
    let ob = (bn == b.wrapping_neg() & 65535) & (b == bn.wrapping_neg() & 65535);
    if !(oa & ob) { return false; }
    // The two directional equalities imply both outputs fit their masks.
    let x = c.clamp(-1.0, 1.0);
    let y = d.clamp(-1.0, 1.0);
    let p = f64::from(x * 127.0);
    let pn = f64::from(y * 127.0);
    let q = f64::from(x * 32767.0);
    let qn = f64::from(y * 32767.0);
    ((f64::from(a as i8) - p).abs() <= 0.5)
    & ((f64::from(an as i8) - pn).abs() <= 0.5)
    & ((f64::from(b as i16) - q).abs() <= 0.5)
    & ((f64::from(bn as i16) - qn).abs() <= 0.5)
}

/// D3D12.CLEAR.SNORM: for every float: NaN 0, clamped to -1..1, c (2^(n-1) - 1) to the nearest
/// integer, halves away from zero, as n-bit two's complement; odd (-c gives the negation)
#[test]
fn snorm_is_the_nearest_for_every_float() {
    // Except for NaNs (where only zero is checked), negation flips exactly
    // the raw sign bit, including signed zeros and infinities. Reuse the
    // two actual conversions for both directions, not one inferred result.
    if let Some(v) = all_sign_magnitudes(snorm_sign_pair) {
        for bits in [v, v | 0x8000_0000] {
            let c = f32::from_bits(bits);
            for n in [8u32, 16] {
                let mask = (1u64 << n) - 1;
                let m = ((1i64 << (n - 1)) - 1) as f32;
                let r = to_snorm(c, n);
                let near = if c.is_nan() {
                    r == 0
                } else {
                    let s = if r >> (n - 1) & 1 == 1 { r as i64 - (1i64 << n) } else { r as i64 };
                    let p = f64::from(c.clamp(-1.0, 1.0) * m);
                    (s as f64 - p).abs() <= 0.5 && to_snorm(-c, n) == r.wrapping_neg() & mask
                };
                assert!(near, "n {n} bits {bits:08x}");
            }
        }
        panic!("paired SNORM law predicate disagrees at magnitude {v:08x}");
    }
}

/// The exact original f32 clamp/adjust/cast rule at both endpoints, including
/// widths above f32's integer precision where adding 0.5 may itself round.
#[test]
fn snorm_endpoint_casts_preserve_precise_f32_rule() {
    for n in 1..=63u32 {
        for c in [f32::NEG_INFINITY, -f32::MAX, -1.0, -0.99999994, -0.5, -0.0, 0.0, 0.5, 0.99999994, 1.0, f32::MAX, f32::INFINITY, f32::NAN] {
            let expected = if c.is_nan() {
                0
            } else {
                let m = ((1u64 << (n - 1)) - 1) as f32;
                let p = c.clamp(-1.0, 1.0) * m;
                let q = if p >= 0.0 { (p + 0.5) as i64 } else { (p - 0.5) as i64 };
                (q as u64) & ((1u64 << n) - 1)
            };
            assert_eq!(to_snorm(c, n), expected, "width {n} input bits {:08x}", c.to_bits());
        }
    }
}

/// D3D12.CLEAR.SRGB: for every float: NaN 0, clamped to 0..1, the documented curve (12.92c up to
/// 0.0031308, else 1.055c^(1/2.4) - 0.055, here in f64) then as UNORM: the level within half a step
/// of it (and 1/1000 of a step for the f32 power the conversion takes)
#[test]
fn srgb_is_the_curve_for_every_float() {
    assert_eq!(all_u32(|v| {
        let c = f32::from_bits(v);
        let r = to_srgb(c, 8);
        if c.is_nan() { return r == 0; }
        let x = f64::from(c.clamp(0.0, 1.0));
        // At the clamped upper endpoint the power is exactly 1; every float
        // still goes through the independent reference and comparison.
        let s = if x <= 0.0031308 { 12.92 * x } else if x == 1.0 { 1.055 - 0.055 } else { 1.055 * x.powf(1.0 / 2.4) - 0.055 };
        r <= 255 && (r as f64 - s * 255.0).abs() <= 0.501
    }), None);
}

/// Verify both sides of the early-zero boundary and the original expression
/// for widths outside the optimized interval. The exhaustive sRGB law above
/// retains its independent f64 curve over every binary32 word.
#[test]
fn srgb_tiny_cutoff_preserves_original_rounding() {
    for n in 0..64u32 {
        let old = |c: f32| {
            if c.is_nan() { return 0; }
            if c <= 0.0 { return to_unorm(0.0, n); }
            if c >= 1.0 { return to_unorm(1.055f32 - 0.055, n); }
            let s = if c <= 0.0031308 { 12.92 * c } else { 1.055 * c.powf(1.0 / 2.4) - 0.055 };
            to_unorm(s, n)
        };
        let edge = f32::from_bits(122u32.saturating_sub(n) << 23);
        for c in [edge.next_down(), edge, edge.next_up(), f32::MIN_POSITIVE, 0.0, -0.0, -edge, 0.0031308, 1.0, f32::INFINITY, f32::NEG_INFINITY, f32::NAN] {
            assert_eq!(to_srgb(c, n), old(c), "width {n} bits {:08x}", c.to_bits());
        }
    }
}

/// D3D12.CLEAR.SRGB: never decreasing over 0..1, 0 at 0, the top at 1
#[test]
fn srgb_never_decreases() {
    assert_eq!(first_decrease(1.0f32.to_bits(), |v| to_srgb(f32::from_bits(v), 8)), None);
    assert_eq!((to_srgb(0.0, 8), to_srgb(1.0, 8)), (0, 255));
}

/// Every possible encoded value has the same reference value regardless of
/// which input produced it. Tabulate that independent arithmetic once, not
/// billions of times in the exhaustive input walk.
fn small_values(e: u32, m: u32, signed: bool) -> Vec<u32> {
    // These formats' independently computed magnitudes are exactly
    // representable in binary32. Unsigned binary32 words preserve their
    // numeric order, including zero; the table still comes from small_value.
    (0..(1u64 << (e + m + u32::from(signed))))
        .map(|h| (small_value(h, e, m, signed).abs() as f32).to_bits()).collect()
}

fn float16_law(v: u32, h: u64, values: &[u32]) -> bool {
    let c = f32::from_bits(v);
    if h >> 16 != 0 { return false; }
    if c.is_nan() { return h & 0x7c00 == 0x7c00 && h & 0x3ff != 0; }
    if c.is_infinite() { return h & 0x7fff == 0x7c00 && (h >> 15 == 1) == (c < 0.0); }
    if h & 0x7c00 == 0x7c00 { return false; }
    let (x, val) = (v & 0x7fff_ffff, values[usize::try_from(h).unwrap()]);
    let next_past = h & 0x7fff == 0x7bff || values[usize::try_from(h + 1).unwrap()] > x;
    // (the sign kept, a zero's too)
    val <= x && next_past && ((h >> 15 == 1) == c.is_sign_negative())
}

fn unsigned_small_float_law(v: u32, h: u64, values: &[u32], ones: u64, inf: u64, top: u64) -> bool {
    let c = f32::from_bits(v);
    if c.is_nan() { return h == ones; }
    if c.is_sign_negative() || c == 0.0 { return h == 0; }
    if c.is_infinite() { return h == inf; }
    if h > top { return false; }
    let (x, val) = (v, values[usize::try_from(h).unwrap()]);
    val <= x && (h == top || values[usize::try_from(h + 1).unwrap()] > x)
}

/// D3D12.CLEAR.FLOAT16: for every float: round to zero (the result's value at most the input's,
/// the next one away from zero past it), too large the largest finite with the sign, infinities
/// kept, NaN a quiet NaN
#[test]
fn float16_rounds_to_zero_for_every_float() {
    let values = small_values(5, 10, true);
    assert_eq!(all_u32(|v| {
        let h = to_small_float(v, 5, 10, true);
        float16_law(v, h, &values)
    }), None);
}

/// D3D12.CLEAR.FLOAT11: 11 and 10-bit floats for every float: as FLOAT16 (round to zero, too large
/// the largest), never negative (a negative value 0), a NaN all ones, +inf kept
#[test]
fn small_floats_round_to_zero_for_every_float() {
    for (e, m) in [(5u32, 6u32), (5, 5)] {
        let ones = (1u64 << (e + m)) - 1;
        let inf = 31u64 << m;
        let top = (30u64 << m) | ((1 << m) - 1);
        let values = small_values(e, m, false);
        assert_eq!(all_u32(|v| {
            let h = to_small_float(v, e, m, false);
            unsigned_small_float_law(v, h, &values, ones, inf, top)
        }), None, "{e} {m}");
    }
}

/// Verify every independent table entry and the original acceptance
/// predicate around both bounds of every possible output code.
#[test]
fn small_float_word_reference_matches_widened_values() {
    for (m, signed) in [(10u32, true), (6, false), (5, false)] {
        let len = 1u64 << (5 + m + u32::from(signed));
        let ones = (1u64 << (5 + m)) - 1;
        let inf = 31u64 << m;
        let top = inf - 1;
        let values = small_values(5, m, signed);
        let old: Vec<_> = (0..len).map(|h| small_value(h, 5, m, signed).abs()).collect();
        for (&word, &value) in values.iter().zip(&old) {
            assert_eq!(f64::from(f32::from_bits(word)), value);
        }
        let old_law = |v: u32, h: u64| {
            let c = f32::from_bits(v);
            if signed {
                if h >> 16 != 0 { return false; }
                if c.is_nan() { return h & 0x7c00 == 0x7c00 && h & 0x3ff != 0; }
                if c.is_infinite() { return h & 0x7fff == 0x7c00 && (h >> 15 == 1) == (c < 0.0); }
                if h & 0x7c00 == 0x7c00 { return false; }
                let (x, val) = (f64::from(c).abs(), old[usize::try_from(h).unwrap()]);
                let next_past = h & 0x7fff == 0x7bff || old[usize::try_from(h + 1).unwrap()] > x;
                val <= x && next_past && ((h >> 15 == 1) == c.is_sign_negative())
            } else {
                if c.is_nan() { return h == ones; }
                if c.is_sign_negative() || c == 0.0 { return h == 0; }
                if c.is_infinite() { return h == inf; }
                if h > top { return false; }
                let (x, val) = (f64::from(c), old[usize::try_from(h).unwrap()]);
                val <= x && (h == top || old[usize::try_from(h + 1).unwrap()] > x)
            }
        };
        let check = |v, h| {
            let actual = if signed { float16_law(v, h, &values) }
                else { unsigned_small_float_law(v, h, &values, ones, inf, top) };
            assert_eq!(actual, old_law(v, h), "width {m} signed {signed} input {v:08x} output {h:016x}");
        };
        for h in (0..len).chain([len, len + 1, u64::MAX]) {
            for v in [0, 0x8000_0000, 1, 0x8000_0001, 0x7f7f_ffff, 0xff7f_ffff,
                      0x7f80_0000, 0xff80_0000, 0x7f80_0001, 0xff80_0001,
                      0x7fc0_0000, 0xffc0_0000, 0x7fff_ffff, 0xffff_ffff] {
                check(v, h);
            }
            for i in [h, h.saturating_add(1)] {
                if let Some(&word) = usize::try_from(i).ok().and_then(|i| values.get(i)) {
                    for v in [word.saturating_sub(1), word, word.saturating_add(1)] {
                        check(v, h);
                        check(v | 0x8000_0000, h);
                    }
                }
            }
        }
    }
}

/// The unsigned small-format boundaries are exact binary32 bit patterns.
#[test]
fn unsigned_small_float_bit_boundaries() {
    for (m, first) in [(5u32, 108u32 << 23), (6, 107 << 23)] {
        let normal = 113u32 << 23;
        let saturated = 143u32 << 23;
        let maximum = (31u64 << m) - 1;
        let infinity = 31u64 << m;
        let nan = (32u64 << m) - 1;
        for (bits, want) in [
            (0, 0), (0x8000_0000, 0), (first - 1, 0), (first, 1),
            (first + 1, 1), (normal - 1, (1 << m) - 1),
            (normal, 1 << m), (normal + 1, 1 << m),
            (saturated - 1, maximum), (saturated, maximum),
            (saturated + 1, maximum), (0x7f7f_ffff, maximum),
            (0x7f80_0000, infinity), (0xff80_0000, 0),
            (0x7f80_0001, nan), (0xff80_0001, nan),
            (0x7fc0_0000, nan), (0xffff_ffff, nan),
        ] {
            assert_eq!(to_small_float(bits, 5, m, false), want, "{bits:08x} {m}");
            if bits < 0x7f80_0000 {
                assert_eq!(to_small_float(bits | 0x8000_0000, 5, m, false), 0, "{bits:08x} {m}");
            }
        }
    }
}

// Decode the binary32 exponent and significand rather than using the host
// floating-point conversion. The sentinel 2^32 is larger than all channels
// tested below; larger magnitudes can be saturated before shifting.
fn integer_magnitude(bits: u32) -> Option<u64> {
    let exponent = bits >> 23 & 255;
    let fraction = bits & 0x7f_ffff;
    if exponent == 255 && fraction != 0 { return None; }
    if exponent < 127 { return Some(0); }
    if exponent >= 159 { return Some(1u64 << 32); }
    let significand = u64::from(fraction | 0x80_0000);
    Some(if exponent >= 150 { significand << (exponent - 150) } else { significand >> (150 - exponent) })
}

fn int_reference(bits: u32, n: u32) -> (u64, u64) {
    int_reference_from_magnitude(bits, integer_magnitude(bits), n)
}

fn int_reference_from_magnitude(bits: u32, mag: Option<u64>, n: u32) -> (u64, u64) {
    let Some(mag) = mag else { return (0, 0); };
    let mask = (1u64 << n) - 1;
    let half = 1u64 << (n - 1);
    if bits >> 31 == 1 {
        (0, mag.min(half).wrapping_neg() & mask)
    } else {
        (mag.min(mask), mag.min(half - 1))
    }
}
fn check_int_law(v: u32) -> bool {
    let c = f32::from_bits(v);
    let mag = integer_magnitude(v);
    ((to_int(c, 8, false), to_int(c, 8, true)) == int_reference_from_magnitude(v, mag, 8))
    & ((to_int(c, 16, false), to_int(c, 16, true)) == int_reference_from_magnitude(v, mag, 16))
    & ((to_int(c, 32, false), to_int(c, 32, true)) == int_reference_from_magnitude(v, mag, 32))
}

#[test]
fn integer_bit_reference_matches_widened_truncation() {
    for n in [8u32, 16, 32] {
        let mask = (1u64 << n) - 1;
        let half = 1u64 << (n - 1);
        let old = |bits: u32| {
            let c = f32::from_bits(bits);
            if c.is_nan() { return (0, 0); }
            let t = f64::from(c).trunc();
            (t.clamp(0.0, mask as f64) as u64, (t.clamp(-(half as f64), (half - 1) as f64) as i64 as u64) & mask)
        };
        for sign in [0, 0x8000_0000] {
            for exponent in 0..=255u32 {
                for fraction in [0, 1, 2, 0x3f_ffff, 0x40_0000, 0x7f_fffe, 0x7f_ffff] {
                    let bits = sign | exponent << 23 | fraction;
                    assert_eq!(int_reference(bits, n), old(bits), "{bits:08x} {n}");
                }
            }
        }
        for value in [0.0, -0.0, 1.0, -1.0, half as f32, -(half as f32), mask as f32, -(mask as f32)] {
            for x in [value.next_down(), value, value.next_up()] {
                assert_eq!(int_reference(x.to_bits(), n), old(x.to_bits()));
            }
        }
    }
}

/// D3D12.CLEAR.INT: for every float: NaN 0, truncated toward zero and clamped to the channel's range
#[test]
fn ints_truncate_and_clamp_for_every_float() {
    // All three widths still check every input, with both signednesses.
    // Share only the independent magnitude decode and the traversal.
    if let Some(v) = all_u32(check_int_law) {
        for n in [8, 16, 32] {
            let c = f32::from_bits(v);
            assert_eq!((to_int(c, n, false), to_int(c, n, true)), int_reference(v, n), "bits {v:08x} n {n}");
        }
        panic!("fused law predicate disagrees at {v:08x}");
    }
}

/// D3D12.CLEAR.FLOAT32: an R32_FLOAT texel holds every input as it is (after D3D12.CLEAR.DENORM)
#[test]
fn float32_holds_every_float() {
    assert_eq!(all_u32(|v| {
        let t = r32_float_texel(std::hint::black_box(flush_denormal(v)));
        std::hint::black_box(t)[..4] == flush_denormal(v).to_le_bytes() && t[4..] == [0; 12]
    }), None);
}
