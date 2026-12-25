//! xorshift32: the generator of `fill` (SPEC.md) and of the case generators; splitmix64: the
//! sampler of the Lean mirrors' domains (src/lean/), whose arguments span up to 64 bits.

#[derive(Clone, Debug)]
pub struct XorShift32(pub u32);

impl XorShift32 {
    pub fn new(seed: u32) -> Self {
        // (0 is a fixed point of xorshift: the executor uses the same substitute)
        XorShift32(if seed == 0 { 0x9e37_79b9 } else { seed })
    }
    pub fn next(&mut self) -> u32 {
        let mut x = self.0;
        x ^= x << 13;
        x ^= x >> 17;
        x ^= x << 5;
        self.0 = x;
        x
    }
    /// uniform enough in lo..=hi (modulo bias is irrelevant for test generation). A span of at
    /// most 2^32 values takes one word, as the cases were generated; a wider one two (high word
    /// first), so the values past lo + 2^32 are reached too (the review of 84b05c8, 4.1: one word
    /// left every value but the lowest 2^32 out, and hi - lo + 1 overflowed for 0..=i64::MAX).
    /// An empty span (hi < lo) gives lo.
    pub fn range(&mut self, lo: i64, hi: i64) -> i64 {
        let Some(span) = Span::of(lo, hi) else { return lo };
        let draw = if span.0 != 0 && span.0 <= 1 << 32 {
            u64::from(self.next())
        } else {
            u64::from(self.next()) << 32 | u64::from(self.next())
        };
        span.at(lo, draw)
    }
    /// range(lo, hi) of a small span, as i16 (the same draw: lossless into f32 and i32)
    pub fn small(&mut self, lo: i16, hi: i16) -> i16 {
        i16::try_from(self.range(i64::from(lo), i64::from(hi))).unwrap_or(lo)
    }
    /// a byte: u8 cannot hold the 256 that range(0, 256) can give
    pub fn byte(&mut self) -> u8 {
        u8::try_from(self.range(0, 255)).unwrap_or(u8::MAX)
    }
    pub fn pick<'a, T>(&mut self, xs: &'a [T]) -> &'a T {
        pick_at(xs, self.range(0, xs.len() as i64 - 1))
    }
    pub fn chance(&mut self, n: u32) -> bool {
        self.next() % n == 0
    }
}

/// xs[i] (an empty list has nothing to pick: it panics, as indexing does)
fn pick_at<T>(xs: &[T], i: i64) -> &T {
    &xs[usize::try_from(i).unwrap_or(0)]
}

/// The number of values of a nonempty span lo..=hi, with zero representing 2^64.
/// A nonempty span never has zero values; the sentinel permits a native-width remainder.
#[derive(Clone, Copy, Debug)]
struct Span(u64);

impl Span {
    fn of(lo: i64, hi: i64) -> Option<Span> {
        if hi < lo { return None; }
        // The exact inclusive length lies in 1..=2^64. It wraps to zero only for the full range.
        Some(Span(hi.cast_unsigned().wrapping_sub(lo.cast_unsigned()).wrapping_add(1)))
    }
    /// lo plus a draw reduced into the span
    fn at(self, lo: i64, draw: u64) -> i64 {
        let off = if self.0 == 0 { draw } else { draw.checked_rem(self.0).unwrap_or(0) };
        // The mathematical lo + off is always in lo..=hi, so the signed result fits.
        lo.cast_unsigned().wrapping_add(off).cast_signed()
    }
}

/// splitmix64 (Steele, Lea, Flood 2014): 64 bits a draw, so a sample of a domain wider than 32
/// bits reaches all of it. The Lean mirrors' samples come from it (kikizake-lint `lean-sampler`),
/// the cases and pixels from XorShift32, whose sequence the goldens were made with.
#[derive(Clone, Debug)]
pub struct Sample64(u64);

impl Sample64 {
    /// (a 32-bit seed, as XorShift32's: the mirrors' seeds stay as they were written)
    pub fn new(seed: u32) -> Self {
        Sample64(u64::from(seed))
    }
    pub fn next(&mut self) -> u64 {
        self.0 = self.0.wrapping_add(0x9e37_79b9_7f4a_7c15);
        let mut z = self.0;
        z = (z ^ (z >> 30)).wrapping_mul(0xbf58_476d_1ce4_e5b9);
        z = (z ^ (z >> 27)).wrapping_mul(0x94d0_49bb_1331_11eb);
        z ^ (z >> 31)
    }
    /// uniform in lo..=hi (lo when hi < lo), any span of i64 (2^64 values at most)
    pub fn range(&mut self, lo: i64, hi: i64) -> i64 {
        let Some(span) = Span::of(lo, hi) else { return lo };
        span.at(lo, self.next())
    }
    /// a byte (a draw's top 8 bits)
    pub fn byte(&mut self) -> u8 {
        u8::try_from(self.next() >> 56).unwrap_or(u8::MAX)
    }
    /// 32 bits (a draw's high half)
    pub fn word(&mut self) -> u32 {
        u32::try_from(self.next() >> 32).unwrap_or(0)
    }
    pub fn pick<'a, T>(&mut self, xs: &'a [T]) -> &'a T {
        let last = i64::try_from(xs.len()).unwrap_or(i64::MAX).saturating_sub(1);
        pick_at(xs, self.range(0, last))
    }
    /// one time in n (never for n = 0)
    pub fn chance(&mut self, n: u32) -> bool {
        self.next().checked_rem(u64::from(n)) == Some(0)
    }
}

#[cfg(test)]
mod span_tests {
    use super::*;

    // Independent wide reference: the inclusive length and offset cannot overflow u128.
    fn wide_span(lo: i64, hi: i64) -> Option<u128> {
        let len = i128::from(hi) - i128::from(lo) + 1;
        u128::try_from(len).ok().filter(|&n| n != 0)
    }

    fn wide_at(lo: i64, len: u128, draw: u64) -> i64 {
        let off = i128::try_from(u128::from(draw) % len).unwrap();
        i64::try_from(i128::from(lo) + off).unwrap()
    }

    #[test]
    fn all_span_boundaries_and_draw_counts_match_wide_arithmetic() {
        let bounds = [i64::MIN, i64::MIN + 1, i64::MIN + 0x1_0000_0000,
            -0x1_0000_0001, -0x1_0000_0000, -1, 0, 1, 0xffff_ffff,
            0x1_0000_0000, 0x1_0000_0001, i64::MAX - 1, i64::MAX];
        let mut x = XorShift32::new(0);
        let mut x_ref = x.clone();
        let mut s = Sample64::new(7);
        let mut s_ref = s.clone();
        for lo in bounds {
            for hi in bounds {
                let len = wide_span(lo, hi);
                for draw in [0, 1, 0xffff_ffff, 0x1_0000_0000, 0x1_0000_0001, u64::MAX - 1, u64::MAX] {
                    assert_eq!(Span::of(lo, hi).map(|r| r.at(lo, draw)), len.map(|n| wide_at(lo, n, draw)));
                }
                for _ in 0..16 {
                    let want_x = len.map_or(lo, |n| {
                        let first = u64::from(x_ref.next());
                        let draw = if n <= 1 << 32 { first } else { first << 32 | u64::from(x_ref.next()) };
                        wide_at(lo, n, draw)
                    });
                    let want_s = len.map_or(lo, |n| wide_at(lo, n, s_ref.next()));
                    assert_eq!(x.range(lo, hi), want_x);
                    assert_eq!(s.range(lo, hi), want_s);
                    assert_eq!(x.next(), x_ref.next());
                    assert_eq!(s.next(), s_ref.next());
                }
            }
        }
    }

    #[test]
    fn random_spans_match_wide_arithmetic() {
        let mut r = Sample64::new(0x4a23);
        for _ in 0..100_000 {
            let lo = r.next().cast_signed();
            let hi = r.next().cast_signed();
            let draw = r.next();
            assert_eq!(Span::of(lo, hi).map(|s| s.at(lo, draw)), wide_span(lo, hi).map(|n| wide_at(lo, n, draw)));
        }
    }
}

