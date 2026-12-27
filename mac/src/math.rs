//! The functions of libm whose answers IEEE 754 fixes, on the bits of doubles, as the cases of the
//! suite `dynamic` expect them.

use std::cmp::Ordering;

const SIGN: u64 = 1 << 63;
const HIDDEN: u64 = 1 << 52;
const EXPONENT: u64 = 0x7FF0_0000_0000_0000;
const QUIET: u64 = 1 << 51;
/// what libSystem gives for an invalid fmod or remainder
const INVALID: u64 = EXPONENT | QUIET;

/// The magnitude as a whole number times 2 to the power of the second value. Only for finite ones.
fn parts(x: f64) -> (u64, i64) {
    let bits = x.to_bits() & !SIGN;
    let field = bits >> 52;
    let fraction = bits & HIDDEN.wrapping_sub(1);
    if field == 0 { (fraction, -1074) } else { (fraction | HIDDEN, i64::try_from(field).unwrap_or(0).saturating_sub(1075)) }
}

fn quieted(x: f64) -> f64 {
    f64::from_bits(x.to_bits() | QUIET)
}

/// x times 2 to the power of n, rounded once, ties to even
pub fn ldexp(x: f64, n: i64) -> f64 {
    if x.is_nan() {
        return quieted(x);
    }
    if x == 0.0 || x.is_infinite() {
        return x;
    }
    let sign = x.to_bits() & SIGN;
    let (mut whole, mut power) = parts(x);
    while whole < HIDDEN {
        whole <<= 1;
        power = power.saturating_sub(1);
    }
    // (the value is 1.f times 2 to the power of `scale`)
    let scale = power.saturating_add(52).saturating_add(n.clamp(-5000, 5000));
    let magnitude = if scale > 1023 {
        EXPONENT
    } else if scale >= -1022 {
        u64::try_from(scale.saturating_add(1023)).unwrap_or(0) << 52 | (whole & HIDDEN.wrapping_sub(1))
    } else {
        let dropped = u32::try_from((-1022_i64).saturating_sub(scale)).unwrap_or(u32::MAX);
        if dropped > 54 {
            0
        } else {
            let kept = whole >> dropped;
            let rest = whole & (1_u64 << dropped).wrapping_sub(1);
            let half = 1_u64 << dropped.saturating_sub(1);
            kept.saturating_add(u64::from(rest > half || (rest == half && kept & 1 == 1)))
        }
    };
    f64::from_bits(sign | magnitude)
}

/// the mantissa in [0.5, 1) and the exponent
pub fn frexp(x: f64) -> (f64, i64) {
    // (frexp, modf and logb give a signaling NaN back as it is)
    if x.is_nan() {
        return (x, 0);
    }
    if x == 0.0 || x.is_infinite() {
        return (x, 0);
    }
    let (mut whole, mut power) = parts(x);
    while whole < HIDDEN {
        whole <<= 1;
        power = power.saturating_sub(1);
    }
    let mantissa = (x.to_bits() & SIGN) | 0x3FE0_0000_0000_0000 | (whole & HIDDEN.wrapping_sub(1));
    (f64::from_bits(mantissa), power.saturating_add(53))
}

/// the fraction and the whole part
pub fn modf(x: f64) -> (f64, f64) {
    if x.is_nan() {
        return (x, x);
    }
    let whole = x.trunc();
    let fraction = if x.is_infinite() { 0.0 } else { x - whole };
    (fraction.copysign(x), whole)
}

pub fn fmod(x: f64, y: f64) -> f64 {
    if !x.is_nan() && !y.is_nan() && (x.is_infinite() || y == 0.0) { f64::from_bits(INVALID) } else { x % y }
}

pub fn remainder(x: f64, y: f64) -> f64 {
    // (an invalid remainder is the x87 default NaN, not the one of fmod)
    if x.is_nan() || y.is_nan() || x.is_infinite() || y == 0.0 {
        return x % y;
    }
    let step = y.abs();
    let twice = step + step;
    let reduced = if twice.is_finite() { x % twice } else { x };
    let mut rest = reduced.abs();
    // (rest is below twice the step: bring it to at most half the step, ties to the even quotient)
    if rest > step - rest {
        rest -= step;
        if rest >= step - rest {
            rest -= step;
        }
    }
    if reduced.is_sign_negative() { -rest } else { rest }
}

pub fn nextafter(x: f64, y: f64) -> f64 {
    if x.is_nan() || y.is_nan() {
        return x + y;
    }
    if x.partial_cmp(&y) == Some(Ordering::Equal) {
        return y;
    }
    if x == 0.0 {
        return f64::from_bits((y.to_bits() & SIGN) | 1);
    }
    let away = (y > x) == (x > 0.0);
    let bits = x.to_bits();
    f64::from_bits(if away { bits.saturating_add(1) } else { bits.saturating_sub(1) })
}

/// nextafter towards an x87 extended number, given by its significand and sign and exponent
pub fn nexttoward(x: f64, significand: u64, top: u16) -> f64 {
    let negative = top & 0x8000 != 0;
    let field = top & 0x7FFF;
    if x.is_nan() {
        return quieted(x);
    }
    if field == 0x7FFF && significand << 1 != 0 {
        return f64::from_bits((u64::from(negative) << 63) | EXPONENT | QUIET | ((significand << 1) >> 12));
    }
    // (the order of a magnitude: its exponent, then its significand with the leading bit at 63)
    let order = |significand: u64, exponent: i64| {
        if significand == 0 { (i64::MIN, 0) } else { (exponent.saturating_sub(i64::from(significand.leading_zeros())), significand << significand.leading_zeros()) }
    };
    let target = if field == 0x7FFF { (i64::MAX, 0) } else { order(significand, i64::from(field.max(1)).saturating_sub(16383)) };
    let (whole, power) = parts(x);
    let own = if x.is_infinite() { (i64::MAX, 0) } else { order(whole, power.saturating_add(63)) };
    let own_negative = x.is_sign_negative();
    let zero = (i64::MIN, 0);
    if own == target && (own_negative == negative || own == zero) {
        return if negative { -x.abs() } else { x.abs() };
    }
    let above = if own_negative == negative { (target > own) != negative } else { !negative };
    nextafter(x, if above { f64::INFINITY } else { f64::NEG_INFINITY })
}

pub fn fdim(x: f64, y: f64) -> f64 {
    if x.is_nan() || y.is_nan() {
        x - y
    } else if x > y {
        x - y
    } else {
        0.0
    }
}

pub fn logb(x: f64) -> f64 {
    if x.is_nan() {
        x
    } else if x.is_infinite() {
        f64::INFINITY
    } else if x == 0.0 {
        f64::NEG_INFINITY
    } else {
        f64::from(i32::try_from(frexp(x).1.saturating_sub(1)).unwrap_or(0))
    }
}

/// the whole part of a finite number, at most 2^63 - 1 in magnitude
fn truncated(n: f64) -> i64 {
    let (whole, power) = parts(n);
    let shift = u32::try_from(power.unsigned_abs().min(63)).unwrap_or(63);
    let magnitude = if power < 0 { whole >> shift } else { whole.checked_mul(1_u64 << shift).unwrap_or(u64::MAX) };
    let magnitude = i64::try_from(magnitude).unwrap_or(i64::MAX);
    if n.is_sign_negative() { magnitude.saturating_neg() } else { magnitude }
}

/// x times 2 to the power of n with its fraction dropped; a zero or an infinity stays as it is
pub fn scalb(x: f64, n: f64) -> f64 {
    if x.is_nan() || n.is_nan() {
        x * n
    } else if x == 0.0 || x.is_infinite() {
        x
    } else if n.is_infinite() {
        if n > 0.0 { x * n } else { x / -n }
    } else {
        ldexp(x, truncated(n))
    }
}
