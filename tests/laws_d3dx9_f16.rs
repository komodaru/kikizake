//! D3DXFloat32To16Array's and D3DXFloat16To32Array's conversions (spec/d3dx9.txt D3DX9.F16,
//! D3DX9.F32) for every 32-bit float and every half: each law runs over all 2^32 bit patterns
//! (or all 2^16), so it is a proof for the whole domain (kind exhaustive). The reference here is
//! integer arithmetic on the float's exact value, apart from the f32 the routines compute in.
use kikizake::model::d3dx9::{f16_one, f16_sse, f16_to_f32, f16_x64, f16_x64_tail};

#[path = "../crates/convert/tests/every/mod.rs"]
mod every;
use every::all_u32;

/// how a value between two steps goes
#[derive(Clone, Copy)]
enum Ties {
    /// to the nearer, a tie to the even step
    Even,
    /// to the nearer, a tie to the step nearer 0
    Down,
    /// to the step nearer 0
    Trunc,
}

/// m 2^e (m < 2^25) as a whole number of steps 2^t, rounded as `ties` says
fn steps(m: u64, e: i32, t: i32, ties: Ties) -> u64 {
    if e >= t {
        return m << (e - t).min(40);
    }
    let sh = u32::try_from(t - e).unwrap_or(64).min(63);
    let (q, rest, half) = (m >> sh, m & ((1u64 << sh) - 1), 1u64 << (sh - 1));
    let up = match ties {
        Ties::Even => rest > half || rest == half && q & 1 == 1,
        Ties::Down => rest > half,
        Ties::Trunc => false,
    };
    q + u64::from(up)
}

/// a finite float's magnitude as m 2^e, m an integer below 2^24
fn exact(i: u32) -> (u64, i32) {
    let (ex, man) = (i >> 23 & 255, u64::from(i & 0x7f_ffff));
    if ex == 0 { (man, -149) } else { (man | 1 << 23, i32::try_from(ex).unwrap_or(0) - 150) }
}

/// the binade of m 2^e (m > 0): the k with 2^k <= m 2^e < 2^(k + 1)
fn binade(m: u64, e: i32) -> i32 {
    e + 63 - i32::try_from(m.leading_zeros()).unwrap_or(0)
}

/// m 2^e (a magnitude) as a half's 15 bits, exponent 31 a number, rounded as `ties` says at
/// the half's step (2^-24 below 2^-14, else 2^(k - 10)); a carry goes into the exponent
fn half_of(m: u64, e: i32, ties: Ties) -> u64 {
    if m == 0 {
        return 0;
    }
    let k = binade(m, e).max(-14);
    let r = steps(m, e, k - 10, ties);
    if k == -14 { r } else { (u64::try_from(k + 15).unwrap_or(0) << 10) + r - 1024 }
}

/// a magnitude below 2^-14 rounded first to a step of 2^-37 as `ties` says (the f32 sum with
/// 2^-14, the f32 product with 2^-112), else as it is
fn pre(m: u64, e: i32, ties: Ties) -> (u64, i32) {
    if m != 0 && binade(m, e) < -14 { (steps(m, e, -37, ties), -37) } else { (m, e) }
}

/// the sign as a half's
fn sign(x: u32) -> u16 {
    u16::try_from(x >> 16 & 0x8000).unwrap_or(0)
}

/// a 15-bit half code with the sign of x
fn with_sign(x: u32, h: u64) -> u16 {
    sign(x) | u16::try_from(h & 0x7fff).unwrap_or(0)
}

/// Each magnitude has two raw words, including signed zero and both signs of every NaN.
/// Preserve all_u32's lowest failing word: a negative failure never hides a later positive one.
fn all_signs(f: impl Fn(u32) -> [bool; 2] + Sync) -> Option<u32> {
    let n = std::thread::available_parallelism().map_or(4, |n| n.get()).min(16);
    let chunk = (1u64 << 31) / n as u64;
    std::thread::scope(|s| {
        let hs: Vec<_> = (0..n as u64).map(|k| {
            let f = &f;
            s.spawn(move || {
                let lo = k * chunk;
                let hi = if k + 1 == n as u64 { 1u64 << 31 } else { lo + chunk };
                let mut negative = None;
                for i in (lo..hi).map(|v| v as u32) {
                    let [pos, neg] = f(i);
                    if !pos {
                        return Some(i);
                    }
                    if !neg && negative.is_none() {
                        negative = Some(i | 0x8000_0000);
                    }
                }
                negative
            })
        }).collect();
        hs.into_iter().filter_map(|h| h.join().unwrap()).min()
    })
}

/// D3DX9.F16 (x86's 8 at a time, x64 GenuineIntel's): infinities and NaNs 0x7c00 of their sign;
/// a finite magnitude below 2^-14 first rounded to 2^-37 with ties to even (the f32 sum with
/// 2^-14), then to the half's step with ties toward zero, past 65504 0x7c00
#[test]
fn sse_halves_are_ties_toward_zero_for_every_float() {
    assert_eq!(all_signs(|i| {
        let h = if i >= 0x7f80_0000 {
            0x7c00
        } else {
            let (m, e) = exact(i);
            let (m, e) = pre(m, e, Ties::Even);
            half_of(m, e, Ties::Down).min(0x7c00)
        };
        [i, i | 0x8000_0000].map(|x| {
            let r = std::hint::black_box(f16_sse(std::hint::black_box(x)));
            r == with_sign(x, h)
        })
    }), None);
}

/// The scalar x86 reference's magnitude calculation is independent of sign.
fn one_by_one_magnitude(i: u32) -> u64 {
    if i > 0x47ff_efff {
        0x7fff
    } else {
        let (m, e) = exact(i);
        let (m, e) = pre(m, e, Ties::Trunc);
        half_of(m, e, Ties::Even)
    }
}

/// D3DX9.F16 (x86's rest one by one): past 0x47ffefff (the tie above 131008, infinities and
/// NaNs) 0x7fff of the sign; a magnitude below 2^-14 first truncated to 2^-37, then every
/// value to the half's step with ties to even, exponent 31 a number
#[test]
fn one_by_one_halves_are_ties_to_even_for_every_float() {
    assert_eq!(all_signs(|i| {
        let h = one_by_one_magnitude(i);
        [i, i | 0x8000_0000].map(|x| {
            let r = std::hint::black_box(f16_one(std::hint::black_box(x)));
            r == with_sign(x, h)
        })
    }), None);
}

/// The original per-word scalar oracle and paired reference agree at every
/// exponent and near the pre-rounding, half-rounding and saturation ties.
#[test]
fn one_by_one_sign_pair_keeps_the_scalar_reference() {
    let check = |i| {
        let h = one_by_one_magnitude(i);
        for x in [i, i | 0x8000_0000] {
            let want = if i > 0x47ff_efff {
                sign(x) | 0x7fff
            } else {
                let (m, e) = exact(i);
                let (m, e) = pre(m, e, Ties::Trunc);
                with_sign(x, half_of(m, e, Ties::Even))
            };
            assert_eq!(with_sign(x, h), want, "{x:08x}");
            assert_eq!(f16_one(x), want, "{x:08x}");
        }
    };
    for ex in 0..=255u32 {
        for man in [0, 1, 0x3ff, 0x400, 0x401, 0xfff, 0x1000, 0x1001,
                    0x1fff, 0x2000, 0x2001, 0x3f_ffff, 0x40_0000, 0x40_0001,
                    0x7f_fffe, 0x7f_ffff] {
            check(ex << 23 | man);
        }
    }
    for i in [0, 1, 0x007f_ffff, 0x0080_0000, 0x327f_ffff, 0x3280_0000,
              0x3280_0001, 0x3300_0000, 0x3300_0401, 0x387f_ffff, 0x3880_0000,
              0x47ff_dfff, 0x47ff_e000, 0x47ff_efff, 0x47ff_f000, 0x47ff_f001,
              0x7f80_0000, 0x7f80_0001, 0x7fc0_0000, 0x7fff_ffff] {
        check(i);
    }
}

/// A negative mismatch at the first magnitude must not hide the lower raw
/// positive mismatch in the next magnitude (or another worker).
#[test]
fn all_signs_returns_the_first_raw_failure() {
    let n = std::thread::available_parallelism().map_or(4, |n| n.get()).min(16);
    let chunk = u32::try_from((1u64 << 31) / n as u64).unwrap();
    // Each lane fails at its first negative and then second positive, so
    // only two magnitudes per lane run despite the full partitioning.
    assert_eq!(all_signs(|i| [i % chunk != 1, i % chunk != 0]), Some(1));
}

/// D3DX9.F16 (x64 AuthenticAMD's 4 at a time): a number clamped to +-131008 (infinities so),
/// a magnitude below 2^-14 rounded first to 2^-37 with ties to even (the f32 product with
/// 2^-112), then to the half's step with ties to even; a NaN quiet (mantissa m | 2^22) as
/// 0x7c00 plus m 2^-13 rounded with ties to even, its carry past 0x7fff leaving the sign alone
#[test]
fn amd_halves_are_ties_to_even_for_every_float() {
    assert_eq!(all_u32(|x| {
        let i = x & 0x7fff_ffff;
        let r = f16_x64(x);
        if i > 0x7f80_0000 {
            let q = steps(u64::from(i & 0x7f_ffff | 0x40_0000), 0, 13, Ties::Even);
            return r == with_sign(x, 0x7c00 + q);
        }
        let (m, e) = exact(i.min(0x47ff_e000));
        let (m, e) = pre(m, e, Ties::Even);
        r == with_sign(x, half_of(m, e, Ties::Even))
    }), None);
}

/// D3DX9.F16 (x64 AuthenticAMD's rest): a NaN 0xffff; infinities and past 131008 the
/// sign's 0x7fff; the magnitude first rounded to the significand's top 11 bits with ties
/// to even (a carry into the exponent), then into the half with the step truncated, so a
/// normal rounds once and a denormal twice (MEASURED golden d3dx9-64 f16-*, all 107 array
/// rests, and D3DX9.LOAD.F16RANGE's b75ffa2a 80e0 the double rounding; the clean-room sum
/// trick rounds the ties of 0x3fdd3000's kind down and is wrong)
#[test]
fn amd_rest_rounds_then_truncates_for_every_float() {
    assert_eq!(all_signs(|mag| {
        let h = if mag > 0x7f80_0000 {
            None // both signs of every NaN return 0xffff
        } else if mag > 0x47ff_efff {
            Some(0x7fff)
        } else {
            let (m, e) = exact(mag);
            if m == 0 {
                Some(0)
            } else {
                // (the f32 significand's bit 13: at the binade's step 2^(k - 10), fixed at 2^-136
                // for a denormal float)
                let q = if mag >> 23 & 0xff == 0 { -136 } else { binade(m, e) - 10 };
                let v = steps(m, e, q, Ties::Even);
                Some(half_of(v, q, Ties::Trunc))
            }
        };
        [mag, mag | 0x8000_0000].map(|x| {
            let r = std::hint::black_box(f16_x64_tail(std::hint::black_box(x)));
            r == h.map_or(0xffff, |h| with_sign(x, h))
        })
    }), None);
}

/// Tiny inputs keep the sign, including subnormal inputs and the fast-path boundary.
#[test]
fn tiny_amd_bulk_halves_keep_the_sign() {
    for mag in [0, 1, 0x007f_ffff, 0x0080_0000, 0x327f_ffff, 0x3280_0000, 0x3280_0001, 0x3300_0000] {
        for s in [0, 0x8000_0000] {
            let x = s | mag;
            assert_eq!(f16_x64(x), sign(x), "{x:#010x}");
        }
    }
    // The documented double-rounded case above the first midpoint must still round up.
    for s in [0, 0x8000_0000] {
        let x = s | 0x3300_0401;
        assert_eq!(f16_x64(x), sign(x) | 1, "{x:#010x}");
    }
}

/// D3DX9.F32: every half as its value, exponent 31 a number like the others (no infinities or
/// NaNs), the sign kept (0x8000 is -0)
#[test]
fn every_half_is_its_value() {
    for h in 0..=u16::MAX {
        let (e, m) = (u32::from(h >> 10 & 31), u32::from(h & 1023));
        let mag = if e == 0 { f32::from_bits(0x3380_0000) * f32::from(h & 1023) } else { f32::from_bits((e + 112) << 23 | m << 13) };
        let want = if h & 0x8000 != 0 { -mag } else { mag };
        assert_eq!(f16_to_f32(h).to_bits(), want.to_bits(), "{h:#06x}");
    }
}

/// D3DX9.F16.CPU: the routine each place of an array goes through, for every length up to 64 on
/// x86 and on x64 with an Intel, an AMD and another vendor's cpuid: x86's and GenuineIntel's
/// 8 at a time as f16_sse and the rest as f16_one, any other vendor's on x64 4 at a time as
/// f16_x64 and the rest as f16_x64_tail. A NaN tells the four apart (7c00, 7fff, 7e00, ffff);
/// the arrays mix it with a number to show that the place, not the value, picks the routine.
#[test]
fn the_routine_is_the_place_and_the_processor() {
    use kikizake::{case, model};
    let nan = 0x7fc0_0000u32;
    assert_eq!([f16_sse(nan), f16_one(nan), f16_x64(nan), f16_x64_tail(nan)], [0x7c00, 0x7fff, 0x7e00, 0xffff]);
    let runs: [(u32, &str); 4] = [(32, "AuthenticAMD"), (64, "GenuineIntel"), (64, "AuthenticAMD"), (64, "HygonGenuine")];
    for (arch, vendor) in runs {
        model::set_arch(arch);
        model::set_cpu(Some(format!("cpu {vendor} fefa3203 1f8bfbff f1bf2fb9")));
        let amd = arch == 64 && vendor != "GenuineIntel";
        let step = if amd { 4 } else { 8 };
        for len in 0..=64usize {
            let w: Vec<u32> = (0..len).map(|i| if i % 3 == 2 { 0x3300_0401 } else { nan }).collect();
            let text = format!("case c\nx9f16{}\nend\n", w.iter().map(|x| format!(" {x:#x}")).collect::<String>());
            let out = model::run_case(&case::parse_cases(&text)[0]).unwrap();
            let bulk = len - len % step;
            let want: String = w
                .iter()
                .enumerate()
                .map(|(i, &x)| {
                    let h = match (amd, i < bulk) {
                        (false, true) => f16_sse(x),
                        (false, false) => f16_one(x),
                        (true, true) => f16_x64(x),
                        (true, false) => f16_x64_tail(x),
                    };
                    format!(" {h:04x}")
                })
                .collect();
            assert_eq!(out, [format!("f16{want}")], "{arch} {vendor} {len}");
        }
    }
    model::set_arch(32);
    model::set_cpu(None);
}
