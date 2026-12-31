//! D3DX's DXT encoder (spec/d3dx9.txt D3DX9.LOAD.NEGFAULT, LOAD.DXTENC): OptimizeRGB's step of a
//! point for every f32 dot, on both builds (kind exhaustive).
use kikizake::model::dxtenc::{step_index, Below, Real, X87};

#[path = "../crates/convert/tests/every/mod.rs"]
mod every;
use every::all_u32_with;

/// Independent expectation for the remaining range (−1.5 < dot < fsteps).
#[inline]
fn middle_step_matches(dot: f32, n: usize, x64: Result<usize, Below>, x86: Result<usize, Below>) -> bool {
    let sum = f64::from(dot) + 0.5;
    // For a sum in [1/4, 3/4], both rounding rules are safely inside
    // the same integer interval. The original truncations are both zero.
    // This reference computes the sum; it does not use the production
    // half-step cutoff or change either actual step_index call.
    if (0.25..=0.75).contains(&sum) {
        return x64 == Ok(0) && x86 == Ok(0);
    }
    let near = (dot + 0.5).trunc();
    // (x86's sum to 24 bits toward zero: never past the exact sum, so trunc of the exact)
    let chop = sum.trunc();
    let ok = |r: Result<usize, Below>, want: f64| r.is_ok_and(|i| i < n && f64::from(u8::try_from(i).unwrap_or(255)) == want);
    ok(x64, f64::from(near)) && ok(x86, chop)
}

/// D3DX9.LOAD.NEGFAULT: for every f32 dot and both step counts, x64 (f32) and x86 (the x87
/// rounding toward zero, as in OptimizeRGB's loop): a dot not below the steps' count (or NaN)
/// takes the last step; one at or below -1.5 has the index -1, x64's access violation and x86's
/// read below the table; any other the step trunc(dot + 0.5), the sum rounded as the build
/// rounds, one of the table's
#[test]
fn the_step_of_every_dot() {
    // The x64 path never consults X87 rounding, and each worker has its own RC.
    for n in [3usize, 4] {
        let fs = if n == 3 { 2.0f32 } else { 3.0 };
        assert_eq!(all_u32_with(|| X87::chop(true), |w| {
            let dot = f32::from_bits(w);
            let low = f64::from(dot) <= -1.5;
            let x64 = step_index(dot, fs, n);
            let x86 = step_index(X87::of(dot), X87::of(fs), n);
            if !(fs > dot) {
                return x64 == Ok(n - 1) && x86 == Ok(n - 1);
            }
            if low {
                return x64 == Err(Below::Fault) && x86 == Err(Below::Unknown);
            }
            middle_step_matches(dot, n, x64, x86)
        }), None, "{n}");
    }
}

/// The fast reference accepts exactly the same result pairs as the prior
/// formula, including wrong integer indices and either error variant.
#[test]
fn middle_step_reference_keeps_exact_acceptance() {
    let old = |dot: f32, n: usize, x64: Result<usize, Below>, x86: Result<usize, Below>| {
        let near = (dot + 0.5).trunc();
        let chop = (f64::from(dot) + 0.5).trunc();
        let ok = |r: Result<usize, Below>, want: f64| r.is_ok_and(|i| i < n && f64::from(u8::try_from(i).unwrap_or(255)) == want);
        ok(x64, f64::from(near)) && ok(x86, chop)
    };
    let outcomes = [
        Err(Below::Fault), Err(Below::Unknown), Ok(0), Ok(1), Ok(2),
        Ok(3), Ok(4), Ok(255), Ok(usize::MAX),
    ];
    let mut dots = vec![
        f32::NEG_INFINITY, f32::INFINITY, f32::NAN, -f32::NAN,
        f32::from_bits(1), f32::from_bits(0x8000_0001),
        -0.0, 0.0, f32::from_bits(0x007f_ffff), f32::from_bits(0x807f_ffff),
        f32::from_bits(0x7f80_0001), f32::from_bits(0xff80_0001),
    ];
    for dot in [-1.5f32, -1.0, -0.5, -0.25, -0.0, 0.0, 0.25, 0.5, 1.5, 2.0, 2.5, 3.0] {
        dots.extend([dot.next_down(), dot, dot.next_up()]);
    }
    for (n, fs) in [(3usize, 2.0f32), (4, 3.0)] {
        for &dot in &dots {
            // Outside this range the unchanged outer test handles NaN,
            // infinity, the high endpoint, or the below-table outcome.
            if !(fs > dot) || f64::from(dot) <= -1.5 { continue; }
            for x64 in outcomes {
                for x86 in outcomes {
                    assert_eq!(middle_step_matches(dot, n, x64, x86), old(dot, n, x64, x86),
                        "{n} dot {:08x} x64 {x64:?} x86 {x86:?}", dot.to_bits());
                }
            }
        }
    }
}

/// The X87 shortcut is only an alternate evaluation of the original stored
/// sum and signed conversion, including the Below outcome and both RC modes.
/// In particular, an extended-precision value adjacent to -1.5 may round
/// differently from its binary32 neighbor, so it stays on the original path.
#[test]
fn x87_half_step_bounds_preserve_the_original_rounded_sum() {
    let mut dots = vec![
        f64::NEG_INFINITY, f64::INFINITY, f64::MIN, f64::MAX,
        f64::from_bits(1), f64::from_bits((1u64 << 63) | 1),
        -0.0, 0.0, f64::NAN, -f64::NAN,
        f64::from_bits(0x7ff0_0000_0000_0001),
        f64::from_bits(0xfff0_0000_0000_0001),
    ];
    for x in [-2147483648.5f64, -2147483648.0, -2.0, -1.5, -1.0, -0.5,
        0.0, 0.25, 0.5, 1.0, 2.0, 3.0, 2147483647.0, 2147483648.0, f64::from(f32::MAX)] {
        dots.extend([x.next_down(), x, x.next_up()]);
    }
    for chop in [false, true] {
        X87::chop(chop);
        for &d in &dots {
            for &f in &dots {
                for n in [0usize, 1, 2, 3, 4, usize::MAX] {
                    let (dot, fsteps) = (X87(d), X87(f));
                    let expected = if !(fsteps > dot) {
                        Ok(n.saturating_sub(1))
                    } else {
                        usize::try_from((dot + X87::of(0.5)).store().trunc_i()).ok().ok_or(Below::Unknown)
                    };
                    assert_eq!(step_index(dot, fsteps, n), expected,
                        "chop {chop}, dot {:016x}, fsteps {:016x}, n {n}", d.to_bits(), f.to_bits());
                }
            }
        }
    }
    X87::chop(false);
}
