//! D3DXLoadSurfaceFromMemory's channel reads and writes (spec/d3dx9.txt D3DX9.LOAD.CONVERT,
//! LOAD.SIGNED): every raw value of every width; into every width the formats have every f32
//! of the clamp's range and every f32 of each sign and exponent past it (kind exhaustive).
use kikizake::model::d3dx9::{luminance, snorm_read, snorm_write, unorm_read, unorm_write};


/// a binary64 rounded to the nearest binary32 (the products and sums below are exact in
/// binary64, so this is the binary32 operation)
fn r32(x: f64) -> f64 {
    f64::from(x as f32)
}

/// the unsigned and the signed widths of D3DFORMAT's integer channels (D3D9.FORMATS)
const UNSIGNED: [u32; 9] = [1, 2, 3, 4, 5, 6, 8, 10, 16];
const SIGNED: [u32; 4] = [5, 8, 10, 16];

/// The exact accepted raw-word domain. Each sign half contains all words
/// whose magnitude is below 1.0, then only the low-zero word of each high half.
const FULL_HIGH: u64 = 0x3f80;
const FULL: u64 = FULL_HIGH << 16;
const HALF_HIGH: u64 = 0x8000;
const HALF_COUNT: u64 = FULL + HALF_HIGH - FULL_HIGH;
const UNSIGNED_COUNT: u64 = FULL + 0x1_0000 - FULL_HIGH;
const SIGNED_COUNT: u64 = 2 * HALF_COUNT;

fn raw_at(index: u64, signed: bool) -> u32 {
    let (sign, offset) = if signed && index >= HALF_COUNT {
        (0x8000_0000, index.wrapping_sub(HALF_COUNT))
    } else { (0, index) };
    let word = if offset < FULL { offset } else { FULL_HIGH.wrapping_add(offset.wrapping_sub(FULL)).wrapping_shl(16) };
    sign | u32::try_from(word).expect("valid accepted index")
}

/// Partition by accepted count, rather than high word, to keep lanes balanced.
/// The first failing raw word still wins across all lanes.
fn all_writes(signed: bool, f: impl Fn(u32) -> bool + Sync) -> Option<u32> {
    let count = if signed { SIGNED_COUNT } else { UNSIGNED_COUNT };
    let n = u64::try_from(std::thread::available_parallelism().map_or(4, |n| n.get()).min(16)).unwrap();
    std::thread::scope(|s| {
        let hs: Vec<_> = (0..n).map(|k| {
            let f = &f;
            let lo = k.wrapping_mul(count).checked_div(n).unwrap();
            let hi = k.wrapping_add(1).wrapping_mul(count).checked_div(n).unwrap();
            s.spawn(move || (lo..hi).map(|i| raw_at(i, signed)).find(|&v| !f(v)))
        }).collect();
        hs.into_iter().filter_map(|h| h.join().unwrap()).min()
    })
}

#[test]
fn write_domain_matches_old_predicate() {
    for signed in [false, true] {
        let count = if signed { SIGNED_COUNT } else { UNSIGNED_COUNT };
        let mut at = 0u64;
        for high in 0..=u16::MAX {
            let first = u32::from(high) << 16;
            let magnitude = if signed { first & 0x7fff_ffff } else { first };
            let len = if magnitude < 0x3f80_0000 { 65536 } else { 1 };
            // Every included range is contiguous and ordered. For a partial
            // high word, only low == 0 was accepted by the old predicate.
            assert_eq!(raw_at(at, signed), first);
            assert_eq!(raw_at(at.wrapping_add(len).wrapping_sub(1), signed), first.wrapping_add(u32::try_from(len.wrapping_sub(1)).unwrap()));
            for low in [0u64, 1, 0x8000, 0xffff] {
                let w = first | u32::try_from(low).unwrap();
                let m = if signed { w & 0x7fff_ffff } else { w };
                let old_accepts = m <= 0x3f80_0000 || m & 0xffff == 0;
                assert_eq!(old_accepts, low < len);
                if old_accepts {
                    assert_eq!(raw_at(at.wrapping_add(low), signed), w);
                }
            }
            at = at.wrapping_add(len);
        }
        assert_eq!(at, count);
        assert_eq!(raw_at(count.wrapping_sub(1), signed), 0xffff_0000);
    }
    assert_eq!((UNSIGNED_COUNT, SIGNED_COUNT), (1_065_402_496, 2_130_739_456));
}

#[test]
fn write_domain_keeps_minimum_failing_word() {
    let n = u64::try_from(std::thread::available_parallelism().map_or(4, |n| n.get()).min(16)).unwrap();
    for signed in [false, true] {
        let count = if signed { SIGNED_COUNT } else { UNSIGNED_COUNT };
        let mut fails = vec![5];
        fails.extend((1..n).map(|k| raw_at(k.wrapping_mul(count).checked_div(n).unwrap(), signed)));
        assert_eq!(all_writes(signed, |v| !fails.contains(&v)), Some(5));
    }
}

/// D3DX9.LOAD.CONVERT, LOAD.SIGNED: every raw value of every width 1..16 (signed 2..16): v
/// times the f32 nearest 1 / (2^n - 1); the two's complement times the f32 nearest
/// 1 / (2^(n-1) - 1), at least -1; each product rounded to f32
#[test]
fn every_raw_channel_reads_as_the_clause() {
    for n in 1..=16u32 {
        let top = (1u64 << n) - 1;
        let inv = r32(1.0 / f64::from(u32::try_from(top).unwrap()));
        for raw in 0..=top {
            let want = r32(f64::from(u32::try_from(raw).unwrap()) * inv);
            assert_eq!(f64::from(unorm_read(raw, n)), want, "{n} {raw}");
        }
        if n < 2 {
            continue;
        }
        let half = 1i64 << (n - 1);
        let inv = r32(1.0 / f64::from(i32::try_from(half - 1).unwrap()));
        for raw in 0..=top {
            let r = i64::try_from(raw).unwrap();
            let s = if r >= half { r - 2 * half } else { r };
            let want = r32(f64::from(i32::try_from(s).unwrap()) * inv).max(-1.0);
            assert_eq!(f64::from(snorm_read(raw, n)), want, "{n} {raw}");
        }
    }
}

// The clamped products are non-negative and at most 65535. Their integer
// floor is exactly a u32 truncation, and the fractional remainder decides
// ties without a floating remainder or floor operation.
fn unsigned_reference(c: f64, n: u32) -> (u64, u64) {
    let m = f64::from((1u32 << n) - 1);
    let x = c * m;
    // The exact binary64 product is the independent reference. A product
    // in [0, 1/4] rounds to zero at x86's nearest integer, and even after
    // the two binary32 roundings on x64 the value is at most 3/4.
    if (0.0..=0.25).contains(&x) { return (0, 0); }
    let lo = x as u32;
    let frac = x - f64::from(lo);
    let x86 = u64::from(lo) + u64::from(frac > 0.5 || frac == 0.5 && lo & 1 != 0);
    let x64 = r32(r32(x) + 0.5) as u64;
    (x86, x64)
}

#[test]
fn unsigned_integer_reference_preserves_floor_and_tie_rule() {
    for n in UNSIGNED {
        let m = f64::from((1u32 << n) - 1);
        for value in [0.0f64, 0.5, 1.0, 1.0 / 3.0, f64::from(f32::from_bits(0x3eff_ffff)), f64::from(f32::from_bits(0x3f00_0001))] {
            let x = value * m;
            let lo = x.floor();
            let old = if x-lo > 0.5 || x-lo == 0.5 && lo % 2.0 != 0.0 { lo + 1.0 } else { lo };
            assert_eq!(unsigned_reference(value,n), (old as u64,r32(r32(x) + 0.5).trunc() as u64));
        }
        // Every exact midpoint between adjacent levels, including both parities.
        for lo in 0..((1u32 << n) - 1) {
            let value = (f64::from(lo)+0.5) / m;
            let x = value*m;
            let floor = x.floor();
            let old = if x-floor > 0.5 || x-floor == 0.5 && floor % 2.0 != 0.0 { floor + 1.0 } else { floor };
            assert_eq!(unsigned_reference(value,n), (old as u64,r32(r32(x)+0.5).trunc() as u64));
        }
    }
}

/// D3DX9.LOAD.CONVERT: every f32 in 0..1 and every one of low 16 bits 0 into every unsigned
/// width: clamped to 0..1 (NaN 1), times 2^n - 1; x86 the exact product rounded to nearest (a
/// half to even), x64 the f32 product plus 1/2 in f32, truncated
#[test]
fn every_f32_writes_unsigned_as_the_clause() {
    assert_eq!(all_writes(false, |w| {
        let v = f32::from_bits(w);
        let c = if v.is_nan() { 1.0 } else { f64::from(v.clamp(0.0, 1.0)) };
        UNSIGNED.iter().all(|&n| {
            let (x86, x64) = unsigned_reference(c, n);
            unorm_write(v, n, false) == x86 && unorm_write(v, n, true) == x64
        })
    }), None);
}

// The clamped value, including the rounded +1/2, stays within i32 for
// each tested signed width. Truncating to i32 is the documented truncation;
// adding the channel modulus only for negative values gives the same residue.
fn signed_reference(c: f64, n: u32) -> u64 {
    let half = 1i32 << (n - 1);
    let x = c * f64::from(half - 1);
    // For either sign, the stored product is within [-1/4, 1/4].
    // The rounded sum lies in [1/4, 3/4], hence truncates to zero.
    if (-0.25..=0.25).contains(&x) { return 0; }
    let t = r32(r32(x) + 0.5) as i32;
    u64::try_from(if t < 0 { t + 2 * half } else { t }).unwrap()
}

#[test]
fn signed_integer_reference_preserves_truncation_and_modulo() {
    for n in SIGNED {
        let half = 1i64 << (n - 1);
        let old = |c: f64| {
            let t = r32(r32(c * f64::from(i32::try_from(half - 1).unwrap())) + 0.5).trunc();
            let t = i64::from(i32::try_from(t as i64).unwrap());
            u64::try_from(t.rem_euclid(2 * half)).unwrap()
        };
        for c in [-1.0,-0.99999994,-0.5,-0.0,0.0,0.5,0.99999994,1.0] { assert_eq!(signed_reference(c,n),old(c)); }
        for q in -half+1..half {
            let c = (q as f64 - 0.5)/(half - 1) as f64;
            for adjacent in [f64::from((c as f32).next_down()), c, f64::from((c as f32).next_up())] {
                let x = adjacent.clamp(-1.0,1.0);
                assert_eq!(signed_reference(x,n),old(x));
            }
        }
    }
}

/// D3DX9.LOAD.SIGNED: every f32 in -1..1 and every one of low 16 bits 0 into every signed
/// width: clamped to -1..1 (NaN 1), times 2^(n-1) - 1 plus 1/2 in f32, truncated toward 0, as
/// the channel's two's complement
#[test]
fn every_f32_writes_signed_as_the_clause() {
    assert_eq!(all_writes(true, |w| {
        let v = f32::from_bits(w);
        let c = if v.is_nan() { 1.0 } else { f64::from(v.clamp(-1.0, 1.0)) };
        SIGNED.iter().all(|&n| {
            signed_reference(c, n) == snorm_write(v, n)
        })
    }), None);
}

/// The reference's conservative product bound must be exactly equivalent
/// to its previous arithmetic, independently of the production shortcuts.
#[test]
fn reference_quarter_product_keeps_both_rounding_rules() {
    let unsigned_old = |c: f64, n: u32| {
        let x = c * f64::from((1u32 << n) - 1);
        let lo = x as u32;
        let frac = x - f64::from(lo);
        let x86 = u64::from(lo) + u64::from(frac > 0.5 || frac == 0.5 && lo & 1 != 0);
        let x64 = r32(r32(x) + 0.5) as u64;
        (x86, x64)
    };
    let signed_old = |c: f64, n: u32| {
        let half = 1i32 << (n - 1);
        let t = r32(r32(c * f64::from(half - 1)) + 0.5) as i32;
        u64::try_from(if t < 0 { t + 2 * half } else { t }).unwrap()
    };
    for n in 1..=16u32 {
        let umax = f64::from((1u32 << n) - 1);
        let smax = f64::from((1u32 << (n - 1)) - 1);
        // Binary64 and binary32 values adjacent to the reference limit,
        // the half-integer tie, and the production cutoff, both signs.
        for m in [umax, smax].into_iter().filter(|&m| m != 0.0) {
            for edge in [0.25 / m, 0.5 / m, f64::from(f32::from_bits(126u32.saturating_sub(n) << 23)),
                         f64::from(f32::from_bits(127u32.saturating_sub(n) << 23))] {
                let narrow = edge as f32;
                for x in [edge.next_down(), edge, edge.next_up(), f64::from(narrow.next_down()),
                          f64::from(narrow), f64::from(narrow.next_up())] {
                    for v in [x, -x] {
                        let c = v.clamp(0.0, 1.0);
                        assert_eq!(unsigned_reference(c, n), unsigned_old(c, n), "unsigned {n} {v}");
                        let c = v.clamp(-1.0, 1.0);
                        assert_eq!(signed_reference(c, n), signed_old(c, n), "signed {n} {v}");
                    }
                }
            }
        }
        // The callers clamp infinities and map every NaN to 1; the
        // independent oracle must preserve both zero encodings too.
        for w in [0u32, 1, 0x007f_ffff, 0x0080_0000, 0x3f80_0000, 0x7f80_0000,
                  0x7f80_0001, 0x7fc0_0000, 0x7fff_ffff] {
            for raw in [w, w | 0x8000_0000] {
                let v = f32::from_bits(raw);
                let unsigned = if v.is_nan() { 1.0 } else { f64::from(v.clamp(0.0, 1.0)) };
                let signed = if v.is_nan() { 1.0 } else { f64::from(v.clamp(-1.0, 1.0)) };
                assert_eq!(unsigned_reference(unsigned, n), unsigned_old(unsigned, n), "unsigned {n} {raw:08x}");
                assert_eq!(signed_reference(signed, n), signed_old(signed, n), "signed {n} {raw:08x}");
            }
        }
    }
}

/// Verify the exact power-of-two shortcut edges for both architectures and
/// signs. The existing exhaustive laws independently check every accepted word.
#[test]
fn tiny_write_cutoffs_preserve_the_original_rounding() {
    for n in 1..=16u32 {
        let edge = f32::from_bits(126u32.saturating_sub(n) << 23);
        for x in [0.0, edge.next_down(), edge, edge.next_up(), 1.0, f32::INFINITY, f32::NAN] {
            for v in [x, -x] {
                let c = if v.is_nan() { 1.0 } else { f64::from(v.clamp(0.0, 1.0)) };
                let (x86, x64) = unsigned_reference(c, n);
                assert_eq!(unorm_write(v, n, false), x86);
                assert_eq!(unorm_write(v, n, true), x64);
            }
        }
        let edge = f32::from_bits(127u32.saturating_sub(n) << 23);
        for x in [0.0, edge.next_down(), edge, edge.next_up(), 1.0, f32::INFINITY, f32::NAN] {
            for v in [x, -x] {
                let c = if v.is_nan() { 1.0 } else { f64::from(v.clamp(-1.0, 1.0)) };
                assert_eq!(snorm_write(v, n), signed_reference(c, n));
            }
        }
    }
}

/// D3DX9.LOAD.CONVERT: luminance of every (r, g, b) of 8-bit reads: 0.2125 r + 0.7154 g +
/// 0.0721 b, each product and sum in f32, left to right
#[test]
fn luminance_is_rec_709_in_f32() {
    let k = |c: f32| f64::from(c);
    for r in 0..=255u64 {
        for g in 0..=255u64 {
            for b in 0..=255u64 {
                let (fr, fg, fb) = (unorm_read(r, 8), unorm_read(g, 8), unorm_read(b, 8));
                let want = r32(r32(r32(k(0.2125) * k(fr)) + r32(k(0.7154) * k(fg))) + r32(k(0.0721) * k(fb)));
                assert_eq!(f64::from(luminance(fr, fg, fb)), want, "{r} {g} {b}");
            }
        }
    }
}
