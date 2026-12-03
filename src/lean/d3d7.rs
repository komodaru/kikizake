//! Mirrors for the software Ramp rasterizer's slope and displacement arithmetic.
use super::{f64_halves, one, sampled, Domain, Mirror};
use crate::model::d3dim::x87_div;

const MIN_SIGNIFICAND: u32 = 1 << 23;
const MAX_SIGNIFICAND: u32 = (1 << 24) - 1;
const SIGNIFICANDS: (i64, i64) = (1 << 23, (1 << 24) - 1);
const NORMAL_EXPONENTS: (i64, i64) = (1, 254);

fn normal(significand: i64, exponent: i64) -> Option<f32> {
    let significand = u32::try_from(significand).ok()?;
    if !(MIN_SIGNIFICAND..=MAX_SIGNIFICAND).contains(&significand) || !(1..=254).contains(&exponent) {
        return None;
    }
    let exponent = u32::try_from(exponent).ok()?;
    Some(f32::from_bits(exponent << 23 | significand.checked_sub(MIN_SIGNIFICAND)?))
}

fn quotient_exponent(numerator: i64, denominator: i64, ne: i64, de: i64) -> Option<i64> {
    let bias = if denominator <= numerator { 127 } else { 126 };
    ne.checked_sub(de)?.checked_add(bias)
}

pub const MIRRORS: &[Mirror] = &[
    Mirror {
        name: "d3d7.ramp_normalized_x87_division",
        lean: "spec/lean/Kikizake/D3d7/RampSlope.lean",
        domain: Domain::Sampled("positive binary32 operands in [1, 2), their significand endpoints and 100,000 fixed random pairs"),
        inputs: |each| sampled(&[SIGNIFICANDS; 2], 100_000, 0xd3d7_5230, each),
        model: |args| {
            let [n, d] = args else { return None };
            one(x87_div(normal(*n, 127)?, normal(*d, 127)?).to_bits())
        },
    },
    Mirror {
        name: "d3d7.ramp_scaled_x87_division",
        lean: "spec/lean/Kikizake/D3d7/RampSlope.lean",
        domain: Domain::Sampled("signed normal binary32 numerators and positive normal denominators with a normal quotient, endpoint combinations and 200,000 fixed random inputs before filtering"),
        inputs: |each| {
            sampled(&[SIGNIFICANDS, SIGNIFICANDS, NORMAL_EXPONENTS, NORMAL_EXPONENTS],
                200_000, 0xd3d7_6230, &mut |args| {
                    if let [n, d, ne, de] = args && quotient_exponent(*n, *d, *ne, *de).is_some_and(|e| (1..=254).contains(&e)) {
                        each(args);
                        each(&[-n, *d, *ne, *de]);
                    }
                });
        },
        model: |args| {
            let [n, d, ne, de] = args else { return None };
            let magnitude = n.checked_abs()?;
            if !quotient_exponent(magnitude, *d, *ne, *de).is_some_and(|e| (1..=254).contains(&e)) {
                return None;
            }
            let numerator = normal(magnitude, *ne)?.copysign(if *n < 0 { -1.0 } else { 1.0 });
            one(x87_div(numerator, normal(*d, *de)?).to_bits())
        },
    },
    Mirror {
        name: "d3d7.ramp_widened_product",
        lean: "spec/lean/Kikizake/D3d7/RampSlope.lean",
        domain: Domain::Sampled("all sign combinations of normal binary32 operands with exponent fields totaling at most 300, endpoint combinations and 100,000 fixed random magnitudes before filtering"),
        inputs: |each| {
            sampled(&[SIGNIFICANDS, SIGNIFICANDS, NORMAL_EXPONENTS, NORMAL_EXPONENTS],
                100_000, 0xd3d7_7220, &mut |args| {
                    if let [m, n, em, en] = args && em + en <= 300 {
                        for (m, n) in [(*m, *n), (-m, *n), (*m, -n), (-m, -n)] {
                            each(&[m, n, *em, *en]);
                        }
                    }
                });
        },
        model: |args| {
            let [m, n, em, en] = args else { return None };
            if em.checked_add(*en)? > 300 {
                return None;
            }
            let a = normal(m.checked_abs()?, *em)?.copysign(if *m < 0 { -1.0 } else { 1.0 });
            let b = normal(n.checked_abs()?, *en)?.copysign(if *n < 0 { -1.0 } else { 1.0 });
            let mut words = f64_halves(f64::from(a) * f64::from(b));
            words.push(i64::from((a * b).to_bits()));
            Some(words)
        },
    },
    Mirror {
        name: "d3d7.ramp_sse_division",
        lean: "spec/lean/Kikizake/D3d7/RampSlope.lean",
        domain: Domain::Sampled("signed normal binary32 numerators and positive normal denominators with a quotient exponent field of 1 through 253 before rounding, endpoint combinations and 200,000 fixed random inputs before filtering"),
        inputs: |each| {
            sampled(&[SIGNIFICANDS, SIGNIFICANDS, NORMAL_EXPONENTS, NORMAL_EXPONENTS],
                200_000, 0xd3d7_6332, &mut |args| {
                    if let [n, d, ne, de] = args && quotient_exponent(*n, *d, *ne, *de).is_some_and(|e| (1..=253).contains(&e)) {
                        each(args);
                        each(&[-n, *d, *ne, *de]);
                    }
                });
        },
        model: |args| {
            let [n, d, ne, de] = args else { return None };
            let magnitude = n.checked_abs()?;
            if !(1..=253).contains(&quotient_exponent(magnitude, *d, *ne, *de)?) {
                return None;
            }
            let numerator = normal(magnitude, *ne)?.copysign(if *n < 0 { -1.0 } else { 1.0 });
            one((numerator / normal(*d, *de)?).to_bits())
        },
    },
];
