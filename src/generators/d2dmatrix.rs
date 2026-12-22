//! The suite `d2dmatrix`: Direct2D's matrix, trigonometry and color-space helpers away from the
//! ordinary angles of `d2d` — radians that need a long reduction, angles a turn rounds up to,
//! skews past a turn, zero signs, NaN payloads and the ends of the color curve.

use super::{Write, XorShift32};

/// a random number of `lo..=hi` as bits
fn pick(r: &mut XorShift32, lo: i64, hi: i64) -> u32 {
    u32::try_from(r.range(lo, hi)).unwrap_or(0)
}

/// bits whose exponent field lies in `lo..=hi`, of either sign
fn spread(r: &mut XorShift32, lo: i64, hi: i64) -> u32 {
    let sign = pick(r, 0, 1) << 31;
    let mantissa = pick(r, 0, 0x7f) << 16 | pick(r, 0, 0xffff);
    sign | pick(r, lo, hi) << 23 | mantissa
}

/// two quiet NaNs told apart by their payload, a signaling one, both infinities, both zeros
const SPECIAL: [u32; 8] = [0x7fc0_1234, 0xffc0_5678, 0x7f80_4321, 0xff80_8765, 0x7f80_0000, 0xff80_0000, 0, 0x8000_0000];

pub fn d2dmatrix() -> String {
    let mut s = String::from("# kikizake suite d2dmatrix: Direct2D matrix, trigonometry and color helpers at their edges.\n");
    let mut r = XorShift32::new(0xd2d0_0236);
    let r = &mut r;
    // radians: every exponent from 2^-10 to 2^127, the ends of the x87 range (2^63) on both sides
    let mut radians: Vec<u32> = (117..255).map(|e| (spread(r, 0, 0) & 0x807f_ffff) | e << 23).collect();
    radians.extend([0x5eff_ffff, 0x5f00_0000, 0x5f00_0001, 0xdf00_0000, 0x7f7f_ffff, 0xff7f_ffff, 1, 0x8000_0001, 0x0080_0000, 0x4049_0fdb, 0x3fc9_0fdb, 0xbfc9_0fdb]);
    radians.extend(SPECIAL);
    radians.extend((0..60).map(|_| spread(r, 100, 200)));
    for a in radians {
        writeln!(s, "case radians-{a:08x}\nd2sincos 0x{a:08x}\nd2tan 0x{a:08x}\nend");
    }
    // rotations: angles below zero that a turn swallows, large angles, special centers
    let mut angles: Vec<u32> = [-1e-10f32, -1e-6, -1e-5, -2e-5, -0.0, 1e-10, 359.99997, -359.99997, 89.99999, 90.00001, 1e7, -1e7, 1e20, -1e20, 3.4e38].map(f32::to_bits).to_vec();
    angles.extend(SPECIAL);
    angles.extend((0..60).map(|_| spread(r, 90, 160)));
    for (i, a) in angles.iter().enumerate() {
        let (x, y) = (spread(r, 120, 135), spread(r, 120, 135));
        writeln!(s, "case turn-{i}\nd2rot 0x{a:08x} 0 0\nd2rot 0x{a:08x} 0x{x:08x} 0x{y:08x}\nend");
    }
    for a in [0x4234_0000u32, 0x42b4_0000, 0x7fc0_1234] {
        for x in SPECIAL {
            for y in [0x4000_0000u32, 0xffc0_9999] {
                writeln!(s, "case turn-center-{a:08x}-{x:08x}-{y:08x}\nd2rot 0x{a:08x} 0x{x:08x} 0x{y:08x}\nend");
            }
        }
    }
    // skews: past a turn, against the centers that skip the translation and the ones that do not
    let mut skews: Vec<[u32; 4]> = Vec::new();
    for a in [45.0f32, -45.0, 180.0, -180.0, 360.0, -360.0, 405.0, 765.0, 1e6, 1e20, -1e-10].map(f32::to_bits).into_iter().chain(SPECIAL) {
        for (x, y) in [(0, 0), (0x8000_0000, 0), (0x4000_0000, 0xc040_0000), (0, 0x3f80_0000)] {
            skews.push([a, 0x41f0_0000, x, y]);
            skews.push([0x41f0_0000, a, x, y]);
        }
    }
    for x in SPECIAL {
        for y in SPECIAL {
            skews.push([0x4234_0000, 0xc1f0_0000, x, y]);
            skews.push([x, y, 0x3f80_0000, 0x4000_0000]);
        }
    }
    skews.extend((0..80).map(|_| [spread(r, 110, 145), spread(r, 110, 145), spread(r, 118, 135), spread(r, 118, 135)]));
    for (i, [ax, ay, x, y]) in skews.into_iter().enumerate() {
        writeln!(s, "case lean-{i}\nd2skew 0x{ax:08x} 0x{ay:08x} 0x{x:08x} 0x{y:08x}\nend");
    }
    // angles whose radians round to a zero, or whose remainder is one: the sign of the slope's zero
    for size in [1u32, 2, 28, 29, 57, 58, 0x0080_0000, 0x43b4_0000, 0x4434_0000, 0x4934_0000] {
        for a in [size, size | 1 << 31] {
            writeln!(s, "case lean-zero-{a:08x}\nd2skew 0x{a:08x} 0x{a:08x} 0 0\nd2skew 0x{a:08x} 0x{a:08x} 1 0\nd2rot 0x{a:08x} 0 1\nend");
        }
    }
    // the color curve: the neighbours of both joints, the first steps above zero and below one
    for (name, from, to, joint) in [("decode", 1, 2, 0.04045f32), ("encode", 2, 1, 0.003_130_8)] {
        for step in 0..9u32 {
            let v = joint.to_bits().wrapping_add(step).wrapping_sub(4);
            writeln!(s, "case joint-{name}-{step}\nd2cs {from} {to} 0x{v:08x} 0x{:08x} 0x{:08x} 1\nend", step.wrapping_add(1), 0x3f7f_ffffu32.wrapping_sub(step));
        }
    }
    s
}
