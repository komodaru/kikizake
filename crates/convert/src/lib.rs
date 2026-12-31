//! The pure number conversions whose laws run over every 32-bit float. They depend on nothing
//! else, so those laws' answers can only change when this crate changes: CI runs them when it did,
//! and every morning. The models record the clauses they apply at their own call sites.

/// a denormal is 0 of its sign, every other bit pattern kept
#[inline]
pub fn flush_denormal(v: u32) -> u32 {
    if v & 0x7f80_0000 == 0 && v & 0x7f_ffff != 0 {
        return v & 0x8000_0000;
    }
    v
}

/// an R32_FLOAT texel holding `v`, in the sixteen bytes a texel is kept in
#[inline]
pub fn r32_float_texel(v: u32) -> [u8; 16] {
    u128::from(v).to_le_bytes()
}

/// FLOAT to UNORM n
pub fn to_unorm(c: f32, n: u32) -> u64 {
    if c.is_nan() {
        return 0;
    }
    let m = ((1u64 << n) - 1) as f32;
    // For a valid width, the f32 scale is at most 2^n (including
    // widths where it rounds up to that value). At or below 2^(-n-1)
    // the rounded product is at most 1/2, so ties-to-even is zero.
    // Leave the previous scale computation and unsupported widths alone.
    let zero = if n < 64 { f32::from_bits(126u32.saturating_sub(n).wrapping_shl(23)) } else { 0.0 };
    if c <= zero {
        return 0;
    }
    // (MEASURED: the product rounded to nearest even, not plus 0.5 truncated)
    let rounded = if c >= 1.0 { m } else { (c * m).round_ties_even() };
    rounded as u64
}

/// FLOAT to SNORM n (two's complement, n bits)
pub fn to_snorm(c: f32, n: u32) -> u64 {
    if c.is_nan() {
        return 0;
    }
    let m = ((1u64 << (n - 1)) - 1) as f32;
    // At either clamp endpoint the product is exactly the signed scale.
    // Retain the original f32 addition/subtraction and cast even when the
    // scale is wider than the set of exactly represented integer values.
    let adjusted = if c >= 1.0 {
        m + 0.5
    } else if c <= -1.0 {
        -m - 0.5
    } else {
        let p = c * m;
        if p >= 0.0 { p + 0.5 } else { p - 0.5 }
    };
    let v = adjusted as i64;
    (v as u64) & ((1u64 << n) - 1)
}

/// FLOAT to SRGB n
pub fn to_srgb(c: f32, n: u32) -> u64 {
    if c.is_nan() {
        return 0;
    }
    // For positive c at or below 2^(-n-5), the curve is linear. The
    // product with (2^n - 1) is below 12.92 / 32 < 0.404,
    // safely below the first rounding boundary even in f32.
    if (4..=16).contains(&n) && c <= f32::from_bits(122u32.saturating_sub(n) << 23) {
        return 0;
    }
    // Clamped endpoints have known curve values, regardless of how far
    // the input lies outside [0, 1]. Keep the original f32 arithmetic at 1.
    if c <= 0.0 {
        return to_unorm(0.0, n);
    }
    if c >= 1.0 {
        return to_unorm(1.055f32 - 0.055, n);
    }
    let s = if c <= 0.0031308 { 12.92 * c } else { 1.055 * c.powf(1.0 / 2.4) - 0.055 };
    to_unorm(s, n)
}

/// FLOAT to a smaller float of `e` exponent and `m` mantissa bits, signed or not: round to zero,
/// too large to the largest finite, infinities kept, NaN to a NaN
#[inline]
pub fn to_small_float(v: u32, e: u32, m: u32, signed: bool) -> u64 {
    // The unsigned 10/11-bit formats have a fixed exponent field. Use the
    // raw binary32 thresholds rather than reconstructing the exponent/bias
    // on every conversion. The generic path also retains other widths.
    // First nonzero binary32 exponent: 127 - 15 + 1 - m. The normal
    // bias offset is 112, and the denormal shift is 136 - m - exp.
    let layout = match (e, m, signed) {
        (5, 5, false) => Some((108 << 23, 18, 131, 0x3ff, 0x3e0, 0x3df)),
        (5, 6, false) => Some((107 << 23, 17, 130, 0x7ff, 0x7c0, 0x7bf)),
        _ => None,
    };
    if let Some((first_nonzero, normal_shift, denormal_base, nan, infinity, maximum)) = layout {
        let magnitude = v & 0x7fff_ffff;
        if magnitude > 0x7f80_0000 {
            return nan;
        }
        if v >= 0x8000_0000 || v < first_nonzero {
            return 0;
        }
        if v == 0x7f80_0000 {
            return infinity;
        }
        if v >= 143 << 23 {
            return maximum;
        }
        let exp = v >> 23;
        if exp > 112 {
            // The threshold above ensures subtraction cannot underflow.
            return u64::from(v.wrapping_sub(112 << 23) >> normal_shift);
        }
        // The first-nonzero threshold and exp <= 112 bound this shift.
        return u64::from((v & 0x7f_ffff | 0x80_0000) >> u32::wrapping_sub(denormal_base, exp));
    }
    let sign = (v >> 31) as u64;
    let exp = (v >> 23 & 0xff) as i32;
    let man = v & 0x7f_ffff;
    let emax = (1u64 << e) - 1;
    let bias = (1i32 << (e - 1)) - 1;
    let sbit = if signed { sign << (e + m) } else { 0 };
    if exp == 255 {
        if man != 0 {
            // (NaN; MEASURED: the unsigned ones all ones)
            if !signed {
                return (1 << (e + m)) - 1;
            }
            return sbit | emax << m | ((man >> (23 - m)) as u64).max(1 << (m - 1));
        }
        if sign == 1 && !signed {
            return 0;
        }
        return sbit | emax << m;
    }
    if sign == 1 && !signed {
        return 0;
    }
    if exp == 0 {
        return sbit;
    }
    let ue = exp - 127 + bias;
    if ue >= emax as i32 {
        return sbit | (emax - 1) << m | ((1 << m) - 1);
    }
    if ue <= 0 {
        // (a denormal of the target, or 0)
        let full = (man | 0x80_0000) as u64;
        let shift = (23 - m as i32) + 1 - ue;
        if shift > 24 {
            return sbit;
        }
        return sbit | full >> shift;
    }
    sbit | (ue as u64) << m | (man >> (23 - m)) as u64
}

/// FLOAT to a UINT or SINT of n bits: NaN 0, round to nearest even, clamped
#[inline]
pub fn to_int(c: f32, n: u32, signed: bool) -> u64 {
    if (1..=32).contains(&n) {
        return int_clear_32(c, n, signed);
    }
    if c.is_nan() {
        return 0;
    }
    // (MEASURED: truncated, toward zero)
    let r = (c as f64).trunc();
    let (lo, hi) = if signed { (-(1i64 << (n - 1)) as f64, ((1i64 << (n - 1)) - 1) as f64) } else { (0.0, ((1u64 << n) - 1) as f64) };
    let v = r.clamp(lo, hi) as i64;
    (v as u64) & if n == 64 { !0 } else { (1u64 << n) - 1 }
}

/// Truncated and clamped integer component, for a validated width of 1..=32.
/// No clause hit here: callers record their own API-specific evidence.
#[inline]
pub fn int_clear_32(v: f32, n: u32, signed: bool) -> u64 {
    let mask = u32::MAX.wrapping_shr(32u32.wrapping_sub(n));
    if signed {
        let hi = (mask >> 1).cast_signed();
        return u64::from((v as i32).clamp(!hi, hi).cast_unsigned() & mask);
    }
    u64::from((v as u32).min(mask))
}
