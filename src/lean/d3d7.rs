//! Mirrors for the software Ramp rasterizer's normalized x87 division.
use super::{one, sampled, Domain, Mirror};
use crate::model::d3dim::x87_div;

const MIN_SIGNIFICAND: u32 = 1 << 23;
const MAX_SIGNIFICAND: u32 = (1 << 24) - 1;

fn normalized(significand: u32) -> Option<f32> {
    if !(MIN_SIGNIFICAND..=MAX_SIGNIFICAND).contains(&significand) {
        return None;
    }
    Some(f32::from_bits(1.0_f32.to_bits() | significand.checked_sub(MIN_SIGNIFICAND)?))
}

pub const MIRRORS: &[Mirror] = &[
    Mirror {
        name: "d3d7.ramp_normalized_x87_division",
        lean: "spec/lean/Kikizake/D3d7/RampSlope.lean",
        domain: Domain::Sampled("positive binary32 operands in [1, 2), their significand endpoints and 100,000 fixed random pairs"),
        inputs: |each| {
            let range = (i64::from(MIN_SIGNIFICAND), i64::from(MAX_SIGNIFICAND));
            sampled(&[range, range], 100_000, 0xd3d7_5230, each);
        },
        model: |args| {
            let [numerator, denominator] = args else { return None };
            let numerator = normalized(u32::try_from(*numerator).ok()?)?;
            let denominator = normalized(u32::try_from(*denominator).ok()?)?;
            one(x87_div(numerator, denominator).to_bits())
        },
    },
];
