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

/// `a` as an integer of 2^-65, `None` where a bit of it is lower (such an angle is under 2^-41,
/// far inside the first quarter)
fn fixed(a: f32) -> Option<u128> {
    let bits = a.to_bits();
    let exponent = (bits >> 23) & 0xff;
    let significand = u128::from(bits & 0x7f_ffff | 0x80_0000);
    // (the last bit of the significand is worth 2^(exponent - 150))
    exponent.checked_sub(150 - 65).and_then(|up| (exponent != 0).then(|| significand << up))
}

/// the x87's FSIN, FCOS, FPTAN of an f32, stored as f64 and rounded to f32: reduced with a pi of
/// 66 bits; from 2^63 up the angle first becomes its remainder (FPREM1) by 2^62 pi
fn x87(f: Trig, a: f32) -> f32 {
    // (2^63, where the instructions stop)
    let size = a.abs();
    let (backward, units) = if size >= 9_223_372_036_854_775_808.0 {
        let whole = size as u128;
        let rest = whole % FAR_TURNS;
        if rest > FAR_TURNS / 2 { (true, (FAR_TURNS - rest) << 65) } else { (false, rest << 65) }
    } else {
        match fixed(size) {
            Some(units) => (false, units),
            None => return single(f.exact(f64::from(a))),
        }
    };
    // (PI_66 of 2^-65 is a right angle)
    let (quarters, rest) = (units / PI_66, units % PI_66);
    let unit = 2f64.powi(-65);
    let value = if rest > PI_66 / 2 {
        f.at(quarters + 1, -((PI_66 - rest) as f64 * unit))
    } else {
        f.at(quarters, rest as f64 * unit)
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
    let right = [(0.0, (0.0, 1.0)), (90.0, (1.0, 0.0)), (180.0, (0.0, -1.0)), (270.0, (-1.0, 0.0))];
    let (s, c) = match right.iter().find(|(at, _)| *at == r) {
        Some((_, exact)) => {
            hit(clause::D2D_ROT_RIGHT);
            *exact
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
