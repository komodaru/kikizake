//! Direct2D's matrix and trigonometry helpers (D2D1MakeRotateMatrix, D2D1MakeSkewMatrix,
//! D2D1SinCos, D2D1Tan). MEASURED bit for bit (golden d2d-32/-64, d2dmatrix-32/-64).

use super::d2d::{single, INDEFINITE, M};
use crate::spec::{clause, hit};

/// the quiet bit of an f32 NaN
const QUIET: u32 = 0x0040_0000;
/// the sign bit of an f32
const SIGN: u32 = 0x8000_0000;
/// pi / 180 as f32
const DEG: f32 = std::f32::consts::PI / 180.0;
/// pi in 2^-64: the 66 bits the x87 reduces an angle with
const PI_66: u128 = 0x3_243f_6a88_85a3_08d3;
/// FLDPI (a 64-bit significand) times 2^62: what an angle outside the x87 range is reduced by
const FAR_TURNS: u128 = 0xc90f_daa2_2168_c235;

/// the answer of an SSE instruction on `a` and `b` (in this order): the first NaN operand quieted,
/// the indefinite NaN of an invalid operation, else `value`
fn settle(a: f32, b: f32, value: f32) -> f32 {
    if !value.is_nan() {
        value
    } else if a.is_nan() {
        f32::from_bits(a.to_bits() | QUIET)
    } else if b.is_nan() {
        f32::from_bits(b.to_bits() | QUIET)
    } else {
        f32::from_bits(INDEFINITE)
    }
}

/// ADDSS
fn add(a: f32, b: f32) -> f32 {
    settle(a, b, a + b)
}

/// SUBSS
fn sub(a: f32, b: f32) -> f32 {
    settle(a, b, a - b)
}

/// MULSS
fn mul(a: f32, b: f32) -> f32 {
    settle(a, b, a * b)
}

/// XORPS with the sign: a NaN changes its sign too
fn neg(a: f32) -> f32 {
    f32::from_bits(a.to_bits() ^ SIGN)
}

/// fmodf(a, 360), its sign the one of `a`; x86's fmodf gives a negative zero back as a positive one
/// (-360 keeps its negative zero)
fn within_turn(a: f32) -> f32 {
    if a == 0.0 && super::arch() == 32 {
        return 0.0;
    }
    settle(a, 360.0, a % 360.0)
}

/// a trigonometric function
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Trig {
    Sin,
    Cos,
    Tan,
}

impl Trig {
    /// the function at `quarters` right angles and `rest` (|rest| <= pi / 4) more
    fn at(self, quarters: u128, rest: f64) -> f64 {
        let odd = quarters % 2 == 1;
        let half = quarters % 4 >= 2;
        match self {
            Trig::Tan if odd => -rest.cos() / rest.sin(),
            Trig::Tan => rest.tan(),
            Trig::Sin | Trig::Cos => {
                let value = if odd == (self == Trig::Sin) { rest.cos() } else { rest.sin() };
                // (the sine is negative in the third and fourth quarter, the cosine in the second and third)
                let negative = if self == Trig::Sin { half } else { half != odd };
                if negative { -value } else { value }
            }
        }
    }

    /// the function in f64
    fn exact(self, a: f64) -> f64 {
        match self {
            Trig::Sin => a.sin(),
            Trig::Cos => a.cos(),
            Trig::Tan => a.tan(),
        }
    }
}

/// the exponent field and the significand of a finite `a`: |a| is the significand times
/// 2^(field - 150) (a subnormal has field 0, and its angle needs no reduction)
fn parts(a: f32) -> (u32, u128) {
    let bits = a.to_bits() & !SIGN;
    (bits >> 23, u128::from(bits & 0x7f_ffff | 0x80_0000))
}

/// `value` 2^-65 as f64, rounded once (a value under 2^66: its upper parts add up exactly)
fn from_units(value: u128) -> f64 {
    let part = |bits: u128, power: i32| u32::try_from(bits & 0xffff_ffff).map_or(0.0, f64::from) * 2f64.powi(power);
    part(value >> 64, -1) + part(value >> 32, -33) + part(value, -65)
}

/// the x87's FSIN, FCOS, FPTAN of an f32, stored as f64 and rounded to f32: reduced with a pi of
/// 66 bits; from 2^63 up (field 190) the angle first becomes its remainder (FPREM1) by 2^62 pi
fn x87(f: Trig, a: f32) -> f32 {
    let (field, significand) = parts(a);
    let (backward, units) = if let Some(up) = field.checked_sub(190) {
        let rest = (significand << 40 << up) % FAR_TURNS;
        if rest > FAR_TURNS / 2 { (true, FAR_TURNS.abs_diff(rest) << 65) } else { (false, rest << 65) }
    } else if let Some(up) = field.checked_sub(150 - 65) {
        (false, significand << up)
    } else {
        // (under 2^-41: far inside the first quarter)
        return single(f.exact(f64::from(a)));
    };
    // (PI_66 of 2^-65 is a right angle)
    let (quarters, rest) = (units / PI_66, units % PI_66);
    let value = if rest > PI_66 / 2 {
        f.at(quarters.wrapping_add(1), -from_units(PI_66.abs_diff(rest)))
    } else {
        f.at(quarters, from_units(rest))
    };
    single(if f != Trig::Cos && backward != a.is_sign_negative() { -value } else { value })
}

/// D2D1SinCos and D2D1Tan of `a` radians: a NaN comes back quieted, an infinity gives the
/// indefinite NaN; on x86 the x87's answer, on x64 the f64 function's
pub fn trig(f: Trig, a: f32) -> f32 {
    if !a.is_finite() {
        return settle(a, a, f32::NAN);
    }
    if super::arch() == 32 { x87(f, a) } else { single(f.exact(f64::from(a))) }
}

/// D2D1MakeRotateMatrix: the angle reduced to 0 <= r <= 360 in f32 (fmod, plus 360 when negative:
/// a tiny negative angle rounds up to 360); r of 0, 90, 180 and 270 has the exact sine and cosine,
/// 360 has not; else the sine and cosine of r (pi / 180 as f32);
/// dx = (1 - cos) cx - cy (-sin), dy = (1 - cos) cy - cx sin, in f32
pub fn rotate(angle: f32, cx: f32, cy: f32) -> M {
    let rest = within_turn(angle);
    let r = if rest < 0.0 { rest + 360.0 } else { rest };
    let exact = match r.to_bits() & !SIGN {
        0 => Some((0.0, 1.0)),
        0x42b4_0000 => Some((1.0, 0.0)),
        0x4334_0000 => Some((0.0, -1.0)),
        0x4387_0000 => Some((-1.0, 0.0)),
        _ => None,
    };
    let (s, c) = match exact {
        Some(exact) => {
            hit(clause::D2D_ROT_RIGHT);
            exact
        }
        None => {
            hit(if r.is_nan() { clause::D2D_ROT_NAN } else { clause::D2D_ROT });
            let t = mul(r, DEG);
            (trig(Trig::Sin, t), trig(Trig::Cos, t))
        }
    };
    let (back, kept) = (neg(s), sub(1.0, c));
    [c, s, back, c, sub(mul(kept, cx), mul(cy, back)), sub(mul(kept, cy), mul(cx, s))]
}

/// the matrix product `a` then `b`, in the order Windows' instructions take their operands (which
/// only NaN operands show)
fn product(a: &M, b: &M) -> M {
    let [a11, a12, a21, a22, ax, ay] = *a;
    let [b11, b12, b21, b22, bx, by] = *b;
    [
        add(mul(a11, b11), mul(b21, a12)),
        add(mul(b22, a12), mul(a11, b12)),
        add(mul(a21, b11), mul(b21, a22)),
        add(mul(a21, b12), mul(b22, a22)),
        add(add(mul(ax, b11), mul(b21, ay)), bx),
        add(add(mul(ax, b12), mul(b22, ay)), by),
    ]
}

/// the slope of a skew by `angle` degrees: tan(fmod(angle, 360) (pi / 180 as f32))
fn slope(angle: f32) -> f32 {
    trig(Trig::Tan, mul(within_turn(angle), DEG))
}

/// D2D1MakeSkewMatrix: m12 the slope of `ay`, m21 the slope of `ax`, the diagonal 1. About the
/// origin that is all; about another center it is the f32 product of the move to the origin, the
/// skew and the move back, so a NaN or infinite element reaches the others
pub fn skew(ax: f32, ay: f32, cx: f32, cy: f32) -> M {
    hit(clause::D2D_SKEW);
    let shape = [1.0, slope(ay), slope(ax), 1.0, 0.0, 0.0];
    if cx == 0.0 && cy == 0.0 {
        return shape;
    }
    product(&product(&[1.0, 0.0, 0.0, 1.0, neg(cx), neg(cy)], &shape), &[1.0, 0.0, 0.0, 1.0, cx, cy])
}
