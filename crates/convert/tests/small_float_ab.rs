//! TEMPORARY diagnostic for PR1101. Remove before merge.
//! The two actual laws are copied from exact old and new float_laws.rs.
//! Only the test attributes/visibility and symmetric opaque production
//! results differ. Ordinary float_laws tests still execute unchanged.
use std::hint::black_box;
use std::io::Write;
use std::time::Instant;
use kikizake_convert::to_small_float;

mod every;
use every::all_u32;

fn small_value(h: u64, e: u32, m: u32, signed: bool) -> f64 {
    let (ex, man) = ((h >> m) & ((1 << e) - 1), h & ((1 << m) - 1));
    let bias = (1i32 << (e - 1)) - 1;
    let v = if ex == 0 { man as f64 * 2f64.powi(1 - bias - m as i32) } else { (1.0 + man as f64 / (1u64 << m) as f64) * 2f64.powi(ex as i32 - bias) };
    if signed && h >> (e + m) & 1 == 1 { -v } else { v }
}

mod old {
    use super::{all_u32, black_box, small_value, to_small_float};

    fn small_values(e: u32, m: u32, signed: bool) -> Vec<f64> {
        (0..(1u64 << (e + m + u32::from(signed)))).map(|h| small_value(h, e, m, signed).abs()).collect()
    }

    /// D3D12.CLEAR.FLOAT16: for every float: round to zero (the result's value at most the input's,
    /// the next one away from zero past it), too large the largest finite with the sign, infinities
    /// kept, NaN a quiet NaN
    pub(super) fn float16_rounds_to_zero_for_every_float() {
        let values = small_values(5, 10, true);
        assert_eq!(all_u32(|v| {
            let c = f32::from_bits(v);
            let h = black_box(to_small_float(v, 5, 10, true));
            if h >> 16 != 0 { return false; }
            if c.is_nan() { return h & 0x7c00 == 0x7c00 && h & 0x3ff != 0; }
            if c.is_infinite() { return h & 0x7fff == 0x7c00 && (h >> 15 == 1) == (c < 0.0); }
            if h & 0x7c00 == 0x7c00 { return false; }
            let (x, val) = (f64::from(c).abs(), values[usize::try_from(h).unwrap()]);
            let next_past = h & 0x7fff == 0x7bff || values[usize::try_from(h + 1).unwrap()] > x;
            // (the sign kept, a zero's too)
            val <= x && next_past && ((h >> 15 == 1) == c.is_sign_negative())
        }), None);
    }

    /// D3D12.CLEAR.FLOAT11: 11 and 10-bit floats for every float: as FLOAT16 (round to zero, too large
    /// the largest), never negative (a negative value 0), a NaN all ones, +inf kept
    pub(super) fn small_floats_round_to_zero_for_every_float() {
        for (e, m) in [(5u32, 6u32), (5, 5)] {
            let ones = (1u64 << (e + m)) - 1;
            let inf = 31u64 << m;
            let top = (30u64 << m) | ((1 << m) - 1);
            let values = small_values(e, m, false);
            assert_eq!(all_u32(|v| {
                let c = f32::from_bits(v);
                let h = black_box(to_small_float(v, e, m, false));
                if c.is_nan() { return h == ones; }
                if c.is_sign_negative() || c == 0.0 { return h == 0; }
                if c.is_infinite() { return h == inf; }
                if h > top { return false; }
                let (x, val) = (f64::from(c), values[usize::try_from(h).unwrap()]);
                val <= x && (h == top || values[usize::try_from(h + 1).unwrap()] > x)
            }), None, "{e} {m}");
        }
    }
}

mod new {
    use super::{all_u32, black_box, small_value, to_small_float};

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
    pub(super) fn float16_rounds_to_zero_for_every_float() {
        let values = small_values(5, 10, true);
        assert_eq!(all_u32(|v| {
            let h = black_box(to_small_float(v, 5, 10, true));
            float16_law(v, h, &values)
        }), None);
    }

    /// D3D12.CLEAR.FLOAT11: 11 and 10-bit floats for every float: as FLOAT16 (round to zero, too large
    /// the largest), never negative (a negative value 0), a NaN all ones, +inf kept
    pub(super) fn small_floats_round_to_zero_for_every_float() {
        for (e, m) in [(5u32, 6u32), (5, 5)] {
            let ones = (1u64 << (e + m)) - 1;
            let inf = 31u64 << m;
            let top = (30u64 << m) | ((1 << m) - 1);
            let values = small_values(e, m, false);
            assert_eq!(all_u32(|v| {
                let h = black_box(to_small_float(v, e, m, false));
                unsigned_small_float_law(v, h, &values, ones, inf, top)
            }), None, "{e} {m}");
        }
    }
}

fn measure(law: &str, arm: &str, repetition: usize, run: fn()) {
    let start = Instant::now();
    run();
    let elapsed = start.elapsed();
    // Write to the actual stream, rather than println!/eprintln!'s libtest
    // capture. A pass marker exists only after the full assertion succeeds.
    let mut out = std::io::stdout().lock();
    writeln!(out, "small_float_ab law={law} arm={arm} repetition={repetition} elapsed_ns={} opaque_result=1 table_included=1 passed=1",
        elapsed.as_nanos()).unwrap();
    out.flush().unwrap();
}

#[test]
fn temporary_small_float_full_domain_abba() {
    let workers = std::thread::available_parallelism().map_or(4, |n| n.get()).min(16);
    {
        let mut out = std::io::stdout().lock();
        writeln!(out, "small_float_ab workers={workers} order=ABBA full_passes=8").unwrap();
        out.flush().unwrap();
    }
    for (law, a, b) in [
        ("half", old::float16_rounds_to_zero_for_every_float as fn(), new::float16_rounds_to_zero_for_every_float as fn()),
        ("unsigned", old::small_floats_round_to_zero_for_every_float as fn(), new::small_floats_round_to_zero_for_every_float as fn()),
    ] {
        // Each call includes identical table-construction timing boundaries,
        // both use actual production outputs, all_u32 and full assertions.
        for (i, (arm, run)) in [("A", a), ("B", b), ("B", b), ("A", a)].into_iter().enumerate() {
            measure(law, arm, i, run);
        }
    }
    let mut out = std::io::stdout().lock();
    writeln!(out, "small_float_ab completed=8").unwrap();
    out.flush().unwrap();
}
